//! The App's client against the REAL Agent.
//!
//! This is increment 0's point: "one kind of event flows end to end, from an
//! installed package on a real machine into the App." The earlier suite proves
//! the client against `mock-agent`; this proves the same client, unchanged,
//! against `symbiotd` — which is the only way to know the mock and the Agent
//! actually agree.
//!
//!   cargo build --offline --release --manifest-path agent/symbiotd/Cargo.toml
//!   cargo test --offline --manifest-path app/agent-client/Cargo.toml
//!
//! Needs no root: `--dev` keeps the socket, store and lock under /tmp.

use agent_client::AgentClient;
use serde_json::json;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::Duration;
use tokio::sync::mpsc;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent().unwrap().parent().unwrap().to_path_buf()
}

struct Agent {
    child: Child,
    socket: PathBuf,
}

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Start `symbiotd --dev` and wait for its readiness line, so no test races
/// the socket being bound.
fn start_agent(tag: &str) -> Agent {
    let root = repo_root();
    let bin = root.join("agent/symbiotd/target/release/symbiotd");
    assert!(
        bin.exists(),
        "build it first: cargo build --offline --release --manifest-path \
         agent/symbiotd/Cargo.toml"
    );
    let dir = std::env::temp_dir().join(format!("symbiot-ac-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("workdir");

    let mut child = Command::new(&bin)
        .arg("--dev")
        .env("SYMBIOT_DEV_DIR", &dir)
        .current_dir(&root)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn symbiotd");

    use std::io::{BufRead, BufReader};
    let mut rdr = BufReader::new(child.stdout.take().expect("stdout"));
    let mut line = String::new();
    rdr.read_line(&mut line).expect("readiness line");
    assert!(line.starts_with("SYMBIOTD_READY"), "got: {line}");
    let meta: serde_json::Value =
        serde_json::from_str(line.split_once(' ').expect("json").1).expect("json");
    let socket = PathBuf::from(meta["socket"].as_str().expect("socket path"));
    Agent { child, socket }
}

#[tokio::test]
async fn the_app_client_handshakes_with_the_real_agent() {
    let a = start_agent("hello");
    let (tx, _rx) = mpsc::channel(64);
    let c = AgentClient::connect(&a.socket, "0.1.0", tx).await.expect("connect");
    assert_eq!(c.info.protocol, "1.0");
    assert_eq!(c.info.role, "owner");
    assert!(!c.info.hostname.is_empty(), "the real Agent reports this machine");
    assert_eq!(c.info.version, env!("CARGO_PKG_VERSION"));
}

#[tokio::test]
async fn status_and_tools_come_back_in_the_shapes_the_app_expects() {
    let a = start_agent("status");
    let (tx, _rx) = mpsc::channel(64);
    let c = AgentClient::connect(&a.socket, "0.1.0", tx).await.expect("connect");

    let st = c.status().await.expect("status");
    // The fields the status bar reads (status-bar behaviours 1 and 2).
    assert_eq!(st["capture"], "capturing");
    assert!(st["latency"]["net_ms"].is_number());
    assert!(st["latency"]["proc_ms"].is_number());
    assert!(st["modules"].is_array());
    assert!(st["rss_mb"].as_f64().unwrap_or(0.0) > 0.0, "a real process has RSS");

    // The module is the /proc poller, and it says so — nothing here should
    // let the App believe eBPF capture is running.
    let modules = serde_json::to_string(&st["modules"]).unwrap();
    assert!(modules.contains("process_poll"), "{modules}");
    assert!(modules.contains("NOT ebpf-process"), "{modules}");

    let tools = c.tools().await.expect("tools");
    assert_eq!(tools.len(), 4, "the four increment 0 descriptors");
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    assert_eq!(names, vec!["capture.pause", "capture.resume", "config.get",
                           "system.modules"]);
}

#[tokio::test]
async fn error_codes_survive_the_round_trip_from_the_real_agent() {
    let a = start_agent("errors");
    let (tx, _rx) = mpsc::channel(64);
    let c = AgentClient::connect(&a.socket, "0.1.0", tx).await.expect("connect");

    // tool-api.md §3's cap, enforced by the Agent and preserved by the client.
    let e = c.query_events(json!({"limit": 5000})).await.expect_err("refused");
    assert_eq!(e.code, "INVALID_ARGS");

    // local-socket-server behaviour 5: a write without a plan.
    let e = c.call("capture.pause", json!({}), None).await.expect_err("refused");
    assert_eq!(e.code, "NEEDS_PLAN", "{e}");

    // tool-registry behaviour 2: bad args, with the pointer.
    let e = c.call("config.get", json!({"section": 123}), None)
        .await.expect_err("refused");
    assert_eq!(e.code, "INVALID_ARGS");
    assert!(e.message.contains("/section"), "the pointer must survive: {e}");

    let e = c.call("nope.nothing", json!({}), None).await.expect_err("refused");
    assert_eq!(e.code, "NOT_FOUND");
}

#[tokio::test]
async fn real_events_reach_the_app_live_and_in_the_store() {
    let a = start_agent("events");
    let (tx, mut rx) = mpsc::channel(256);
    let c = AgentClient::connect(&a.socket, "0.1.0", tx).await.expect("connect");

    let sub = c.subscribe_events(json!({})).await.expect("subscribe");

    // Something the /proc poller can actually see: alive across a scan.
    // A microsecond-lived process would be missed, which capture.rs documents
    // and S3 established — so this test does not depend on that.
    let mut kids: Vec<Child> = (0..3)
        .map(|_| Command::new("/bin/sleep").arg("2").spawn().expect("spawn"))
        .collect();

    let batch = tokio::time::timeout(Duration::from_secs(25), rx.recv())
        .await
        .expect("a push within 25 s")
        .expect("channel open");
    assert_eq!(batch.subscription, sub);
    assert!(!batch.items.is_empty());

    // Every pushed event carries the full envelope the normalizer assigns.
    for e in &batch.items {
        for k in ["schema", "@timestamp", "event", "agent", "host", "symbiot"] {
            assert!(e.get(k).is_some(), "pushed event is missing {k}: {e}");
        }
        assert_eq!(e["event"]["id"].as_str().unwrap_or("").len(), 26, "a ULID");
        assert!(e["event"]["sequence"].as_u64().unwrap_or(0) >= 1);
    }

    for k in kids.iter_mut() {
        let _ = k.wait();
    }

    // And the same events are queryable from the encrypted store.
    let page = c.query_events(json!({"limit": 100})).await.expect("query");
    let items = page["items"].as_array().expect("items");
    assert!(!items.is_empty(), "the store should hold what was pushed");
    let cats: Vec<&str> = items
        .iter()
        .filter_map(|e| e["event"]["category"].as_str())
        .collect();
    assert!(cats.contains(&"agent"), "agent/start is stored: {cats:?}");

    c.unsubscribe_events(&sub).await.expect("unsubscribe");
}
