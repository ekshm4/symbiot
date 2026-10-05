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
