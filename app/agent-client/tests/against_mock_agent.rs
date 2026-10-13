//! agent-client against the real `mock-agent`, over a real Unix socket.
//! This is increment 0 step 2's goal: the App's client talking to the mock
//! rather than to a fake of itself.
//!
//! Run from the repo root so the fixture path resolves:
//!   cargo test --manifest-path app/agent-client/Cargo.toml

use agent_client::{AgentClient, DEFAULT_TOOL_TIMEOUT};
use serde_json::json;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tokio::sync::mpsc;

fn repo_root() -> PathBuf {
    // CARGO_MANIFEST_DIR is <root>/app/agent-client
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent().unwrap()
        .parent().unwrap()
        .to_path_buf()
}

struct Mock {
    child: Child,
    socket: String,
}

impl Drop for Mock {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// Start mock-agent and wait for its readiness line.
fn start_mock(tag: &str, extra: &[&str]) -> Mock {
    let root = repo_root();
    let bin = root.join("tools/mocks/mock-agent/target/release/mock-agent");
    assert!(
        bin.exists(),
        "build it first: cargo build --release --offline in tools/mocks/mock-agent"
    );
    let socket = format!("/tmp/symbiot-ac-{tag}.sock");
    let _ = std::fs::remove_file(&socket);

    let mut child = Command::new(&bin)
        .args(["--socket", &socket])
        .args(["--fixtures", root.join("tools/fixtures").to_str().unwrap()])
        .args(["--scenario", "quiet_day"])
        .args(extra)
        .stdout(Stdio::piped())
        .spawn()
        .expect("spawn mock-agent");

    // Block until it prints MOCK_AGENT_READY, so the test never races the bind.
    use std::io::{BufRead, BufReader};
    let mut rdr = BufReader::new(child.stdout.take().expect("stdout"));
    let mut line = String::new();
    rdr.read_line(&mut line).expect("read ready line");
    assert!(line.starts_with("MOCK_AGENT_READY"), "got: {line}");

    Mock { child, socket }
}

#[tokio::test]
async fn hello_handshake_reports_agent_identity() {
    let m = start_mock("hello", &["--speed", "100"]);
    let (tx, _rx) = mpsc::channel(64);
    let c = AgentClient::connect(&m.socket, "0.1.0", tx).await.expect("connect");
    assert_eq!(c.info.protocol, "1.0");
    assert_eq!(c.info.role, "owner");
    assert_eq!(c.info.hostname, "ek-laptop");
    assert!(!c.info.id.is_empty());
}

#[tokio::test]
async fn role_is_taken_from_the_handshake() {
    let m = start_mock("viewer", &["--role", "viewer"]);
    let (tx, _rx) = mpsc::channel(64);
    let c = AgentClient::connect(&m.socket, "0.1.0", tx).await.expect("connect");
    assert_eq!(c.info.role, "viewer");
}

#[tokio::test]
async fn methods_map_to_tool_api_and_preserve_codes() {
    let m = start_mock("methods", &[]);
    let (tx, _rx) = mpsc::channel(64);
    let c = AgentClient::connect(&m.socket, "0.1.0", tx).await.expect("connect");

    let st = c.status().await.expect("status");
    assert_eq!(st["capture"], "capturing");
    assert!(st["latency"]["net_ms"].is_number());

    let tools = c.tools().await.expect("tools");
    assert_eq!(tools.len(), 4);

    let page = c.query_events(json!({"limit": 5})).await.expect("query");
    assert_eq!(page["items"].as_array().unwrap().len(), 5);
    assert_eq!(page["total"], 255);

    // Behaviour 2: the contract's error `code` is preserved, not flattened.
    let too_big = c.query_events(json!({"limit": 5000})).await;
    let err = too_big.expect_err("limit over 1000 must be refused");
    assert_eq!(err.code, "INVALID_ARGS");

    let missing = c.call("nope.nothing", json!({}), None).await;
    assert_eq!(missing.expect_err("unimplemented").code, "NOT_FOUND");
}

#[tokio::test]
async fn subscriptions_forward_batches_with_dropped_counts() {
    let m = start_mock("subs", &["--speed", "100"]);
    let (tx, mut rx) = mpsc::channel(256);
    let c = AgentClient::connect(&m.socket, "0.1.0", tx).await.expect("connect");

    let sub = c.subscribe_events(json!({})).await.expect("subscribe");
    assert!(!sub.is_empty());

    let first = tokio::time::timeout(Duration::from_secs(20), rx.recv())
        .await
        .expect("a batch within 20 s")
        .expect("channel open");

    assert_eq!(first.subscription, sub);
    assert!(!first.items.is_empty());
    // Behaviour 4: at most 200 items per forwarded batch.
    assert!(first.items.len() <= agent_client::BATCH_MAX);
    // dropped is passed through, not recomputed.
    assert_eq!(first.dropped, 0);
    // Sequences arrive in order.
    let seqs: Vec<u64> = first.items.iter()
        .map(|i| i["event"]["sequence"].as_u64().unwrap()).collect();
    let mut sorted = seqs.clone();
    sorted.sort_unstable();
    assert_eq!(seqs, sorted);

    c.unsubscribe_events(&sub).await.expect("unsubscribe");
    assert_eq!(
        c.unsubscribe_events("nope").await.expect_err("unknown sub").code,
        "NOT_FOUND"
    );
}

#[tokio::test]
async fn a_request_that_never_answers_times_out_with_TIMEOUT() {
    // Behaviour 5. The deadline is tool_timeout + a FIXED 5 s grace, so the
    // injected latency has to exceed the grace for any timeout to be possible
    // at all -- with --latency 3000 the grace alone covers it and nothing times
    // out however small tool_timeout is. That is the spec working as written,
    // not a bug, and it is why this uses 7 s.
    let m = start_mock("timeout", &["--latency", "7000"]);
    let (tx, _rx) = mpsc::channel(8);
    let c = AgentClient::connect(&m.socket, "0.1.0", tx).await.expect("connect");

    let started = std::time::Instant::now();
    let err = c
        .request("system.status", json!({}), Duration::from_millis(0))
        .await
        .expect_err("must time out");
    assert_eq!(err.code, "TIMEOUT");
    // It waited the grace, not the 30 s default tool timeout.
    let waited = started.elapsed();
    assert!(waited >= Duration::from_secs(4), "returned too early: {waited:?}");
    assert!(waited < DEFAULT_TOOL_TIMEOUT, "waited {waited:?}");
}

#[tokio::test]
async fn a_closed_connection_fails_waiters_rather_than_hanging() {
    let m = start_mock("dropped", &["--drop-after", "1"]);
    let (tx, _rx) = mpsc::channel(8);
    let c = AgentClient::connect(&m.socket, "0.1.0", tx).await.expect("connect");
    tokio::time::sleep(Duration::from_millis(1400)).await;
    // The Agent has closed the connection. A waiter must learn that promptly
    // rather than sit until its timeout.
    let started = std::time::Instant::now();
    let err = c.status().await.expect_err("connection is gone");
    assert_eq!(err.code, "INTERNAL");
    assert!(started.elapsed() < Duration::from_secs(5), "waited {:?}", started.elapsed());
}

// ------------------------- behaviour 6: resume_after_reconnect

/// After a reconnect, subscriptions are re-established and missed events are
/// fetched by sequence.
///
/// The order is the claim: subscribe FIRST, then backfill. Subscribing first
/// leaves a window where an event arrives live and is also backfilled — a
/// duplicate, which the UI de-duplicates by sequence. Querying first leaves a
/// window where an event is in neither, which nothing can recover.
#[tokio::test]
async fn resume_after_reconnect() {
    let m = start_mock("resume", &[]);
    let (tx, mut rx) = mpsc::channel(256);

    let c = AgentClient::connect(&m.socket, "0.1.0", tx.clone())
        .await
        .expect("connect");
    let mut state = agent_client::ResumeState::default();

    let sub = c
        .subscribe_events(json!({"where": {"category": "network"}}))
        .await
        .expect("subscribe");
    state.remember(&sub, json!({"where": {"category": "network"}}));
    assert_eq!(state.subscriptions.len(), 1);

    // Whatever the mock pushes, the highest sequence is remembered.
    let _ = tokio::time::timeout(Duration::from_millis(400), rx.recv()).await;
    while let Ok(Some(b)) = tokio::time::timeout(Duration::from_millis(100), rx.recv()).await {
        state.note_batch(&b);
    }

    // The connection goes away. A new client is what a reconnect actually is:
    // the old subscription id belonged to a connection that is gone.
    drop(c);
    let c2 = AgentClient::connect(&m.socket, "0.1.0", tx)
        .await
        .expect("reconnect");

    let before = state.subscriptions.clone();
    let (ids, backfill) = c2.resume(&mut state).await.expect("resume");

    // Every subscription is re-established, and with a NEW id — reusing the
    // old one would have the App cancel a subscription that is not its own.
    assert_eq!(ids.len(), before.len(), "one new id per remembered subscription");
    assert_eq!(state.subscriptions.len(), before.len());
    for (new_id, _) in &state.subscriptions {
        assert!(!new_id.is_empty());
    }

    // The backfill is a list (possibly empty if nothing was missed), and the
    // remembered sequence never goes backwards.
    let seqs: Vec<u64> = backfill
        .iter()
        .filter_map(|e| e["event"]["sequence"].as_u64())
        .collect();
    for s in &seqs {
        assert!(
            *s >= 1,
            "a backfilled event must carry a sequence; got {backfill:?}"
        );
    }
    if let Some(max) = seqs.iter().max() {
        assert!(
            state.last_sequence >= *max,
            "the remembered sequence must cover everything backfilled"
        );
    }

    // Resuming again from the updated state returns nothing new, which is
    // what makes the loop safe to run on every reconnect.
    let (_, again) = c2.resume(&mut state).await.expect("resume twice");
    assert!(
        again.is_empty(),
        "a second resume must not re-deliver what the first one did: {again:?}"
    );
}

/// `ResumeState` tracks the MAXIMUM sequence, not the last one seen.
///
/// Batches from two subscriptions interleave, so "the most recent number"
/// can go backwards; resuming from a number that went backwards re-fetches
/// events the App already had.
#[test]
fn resume_state_tracks_the_highest_sequence() {
    let mut s = agent_client::ResumeState::default();
    assert_eq!(s.last_sequence, 0);

    let batch = |seqs: &[u64]| agent_client::PushBatch {
        subscription: "s-1".into(),
        items: seqs
            .iter()
            .map(|n| json!({"event": {"sequence": n}}))
            .collect(),
        dropped: 0,
    };

    s.note_batch(&batch(&[1, 2, 3]));
    assert_eq!(s.last_sequence, 3);

    // An older batch arriving late must NOT move it backwards.
    s.note_batch(&batch(&[2]));
    assert_eq!(s.last_sequence, 3, "an interleaved older batch cannot rewind it");

    s.note_batch(&batch(&[7, 5]));
    assert_eq!(s.last_sequence, 7, "the maximum, not the last element");

    // An item with no sequence is ignored rather than resetting it.
    s.note_batch(&agent_client::PushBatch {
        subscription: "s-1".into(),
        items: vec![json!({"event": {}})],
        dropped: 0,
    });
    assert_eq!(s.last_sequence, 7);

    // remember/forget are idempotent, so a re-subscribe does not leave two
    // entries that would both be re-established on the next reconnect.
    s.remember("a", json!({"x": 1}));
    s.remember("a", json!({"x": 2}));
    assert_eq!(s.subscriptions.len(), 1);
    assert_eq!(s.subscriptions[0].1["x"], 2, "the latest filter wins");
    s.remember("b", json!({}));
    assert_eq!(s.subscriptions.len(), 2);
    s.forget("a");
    assert_eq!(s.subscriptions.len(), 1);
    assert_eq!(s.subscriptions[0].0, "b");
    s.forget("nope");
    assert_eq!(s.subscriptions.len(), 1, "forgetting an unknown id changes nothing");
}

// --------------------------- behaviour 7: keys_stay_in_rust

/// Webview JavaScript never receives TLS keys or certificates.
///
/// This is asserted STRUCTURALLY rather than by inspecting a message: the
/// crate has no TLS dependency at all, and nothing it sends to the webview
/// carries a key, so there is no message that could leak one. A test that
/// only checked one message would pass while a second code path leaked.
#[test]
fn keys_stay_in_rust() {
    let manifest = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .expect("the crate's own manifest");

    // No TLS crate is a dependency, so there is no key material in this
    // process to hand anywhere.
    for tls in ["rustls", "native-tls", "openssl", "tokio-rustls", "tokio-native-tls"] {
        assert!(
            !manifest.contains(tls),
            "{tls} is a dependency now; behaviour 7 needs re-checking by hand"
        );
    }

    // And the types that cross to the webview carry no key-ish field. These
    // are the only shapes the client hands out.
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
        .expect("source");
    for forbidden in ["private_key", "client_key", "pkcs8", "BEGIN PRIVATE KEY",
                      "identity", "cert_pem", "key_pem"] {
        assert!(
            !src.contains(forbidden),
            "{forbidden} appears in the client; behaviour 7 needs re-checking"
        );
    }

    // A PushBatch — the one thing pushed to the webview unprompted — has
    // exactly three fields, none of them key material.
    let b = agent_client::PushBatch {
        subscription: "s".into(),
        items: vec![json!({"event": {"sequence": 1}})],
        dropped: 0,
    };
    let debug = format!("{b:?}");
    assert!(debug.contains("subscription") && debug.contains("items")
            && debug.contains("dropped"), "{debug}");
    assert!(!debug.to_lowercase().contains("key"), "{debug}");
}
