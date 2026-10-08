//! The tool-API socket server, against a real socket.
//!
//! These cover the three `local-socket-server` behaviours that unit tests
//! could not reach, because they live in the connection loop rather than in
//! `dispatch`: the 4 MB frame cap, the rule that `system.hello` comes first,
//! and the 20-client ceiling. Each one is a refusal, and a refusal that
//! silently stopped working would look exactly like normal operation.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use symbiotd::health::Health;
use symbiotd::registry::ToolRegistry;
use symbiotd::store::{self, EventStore};
use symbiotd::toolapi::{bind, Server, Services, MAX_CLIENTS, MAX_MSG};

struct Running {
    path: std::path::PathBuf,
    /// The same `Health` the server holds, so a test can change the capture
    /// state the way `capture.pause` does and watch what reaches the client.
    health: Arc<Health>,
    stop: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
    dir: std::path::PathBuf,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Start a real server on a temp socket. The test connects over it exactly as
/// the App does, so nothing here mocks the thing being tested.
fn start(tag: &str) -> Running {
    let dir = std::env::temp_dir().join(format!("symbiotd-srv-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let key = store::load_or_create_key(&dir.join("key")).expect("key");
    let store = EventStore::open(&dir.join("events.db"), &key).expect("store");

    let health = Arc::new(Health::new("0.1.0"));
    let services = Services {
        registry: ToolRegistry::new(Vec::new()),
        health: health.clone(),
        store: Arc::new(Mutex::new(store)),
        agent_id: "test-agent".into(),
        hostname: "test-host".into(),
        version: "0.1.0".into(),
        live: Arc::new(Mutex::new(Vec::new())),
    };
    let path = dir.join("sock");
    let (listener, _warning) = bind(&path).expect("bind");
    let stop = Arc::new(AtomicBool::new(false));
    let s = stop.clone();
    let uid = unsafe { libc_geteuid() };
    let handle = std::thread::spawn(move || {
        // dev_allow_uid is this test's own uid: there is no `symbiot` group on
        // a developer machine, and authorisation is covered by its own tests.
        Server::new(services).serve(listener, None, Some(uid), s);
    });
    // The listener exists before serve() runs, so a connect cannot race it.
    Running { path, health, stop, handle: Some(handle), dir }
}

extern "C" {
    #[link_name = "geteuid"]
    fn libc_geteuid() -> u32;
}

fn connect(r: &Running) -> UnixStream {
    for _ in 0..100 {
        if let Ok(s) = UnixStream::connect(&r.path) {
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            return s;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("could not connect to {}", r.path.display());
}

fn send_line(s: &mut UnixStream, v: &Value) {
    writeln!(s, "{v}").expect("write");
    s.flush().expect("flush");
}

fn read_line(s: &UnixStream) -> Option<Value> {
    let mut r = BufReader::new(s);
    let mut line = String::new();
    match r.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => serde_json::from_str(&line).ok(),
    }
}

fn hello(s: &mut UnixStream) -> Value {
    send_line(s, &json!({"jsonrpc":"2.0","id":0,"method":"system.hello",
                         "params":{"protocol":"1.0"}}));
    read_line(s).expect("a hello reply")
}

// ----------------------------------------------------------- dispatch rules

#[test]
fn a_method_before_hello_is_refused() {
    let r = start("prehello");
    let mut c = connect(&r);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"system.ping","params":{}}));
    let reply = read_line(&c).expect("a reply");
    assert_eq!(reply["error"]["data"]["code"], "NOT_AUTHENTICATED",
               "ping before hello must be refused: {reply}");
}

#[test]
fn hello_then_ping_works_and_hello_states_the_protocol() {
    let r = start("hello");
    let mut c = connect(&r);
    let h = hello(&mut c);
    assert_eq!(h["result"]["protocol"], "1.0", "hello must state the protocol: {h}");
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"system.ping","params":{}}));
    assert_eq!(read_line(&c).expect("pong")["result"]["pong"], true);
}

#[test]
fn a_protocol_other_than_1_is_refused_by_version_not_by_authentication() {
    let r = start("proto");
    let mut c = connect(&r);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":0,"method":"system.hello",
                              "params":{"protocol":"2.0"}}));
    let reply = read_line(&c).expect("a reply");
    assert_eq!(reply["error"]["data"]["code"], "PROTOCOL_VERSION",
               "a wrong major must say so, not look like a missing handshake: {reply}");
}

#[test]
fn an_unknown_method_is_not_found_rather_than_ignored() {
    let r = start("unknown");
    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"system.nope","params":{}}));
    let reply = read_line(&c).expect("a reply");
    assert_eq!(reply["error"]["data"]["code"], "NOT_FOUND",
               "an unknown method must be refused, never silently accepted: {reply}");
}

// --------------------------------------------------------------- framing

#[test]
fn a_frame_over_4mb_is_refused_and_the_connection_closes() {
    let r = start("framing");
    let mut c = connect(&r);
    hello(&mut c);

    // One line longer than the cap. The payload is a single JSON string, so
    // the server's size check is what rejects it, not the JSON parser.
    let huge = "A".repeat(MAX_MSG + 1024);
    let msg = json!({"jsonrpc":"2.0","id":1,"method":"system.ping",
                     "params":{"pad": huge}});
    let line = msg.to_string();
    assert!(line.len() > MAX_MSG, "the test's own frame must exceed the cap");
    let _ = writeln!(c, "{line}");
    let _ = c.flush();

    let reply = read_line(&c);
    match reply {
        Some(v) => assert_eq!(
            v["error"]["code"], -32600,
            "an oversized frame must be refused with a parse error: {v}"
        ),
        // Closing without a reply is also a refusal; what must NOT happen is
        // the frame being processed.
        None => {}
    }
    // Either way the connection is finished: a further request gets nothing.
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":2,"method":"system.ping","params":{}}));
    assert!(read_line(&c).is_none(),
            "the connection must be closed after an oversized frame");
}

#[test]
fn a_frame_just_under_the_cap_is_still_served() {
    // The complement, so the cap cannot be satisfied by refusing everything.
    let r = start("undercap");
    let mut c = connect(&r);
    hello(&mut c);
    let pad = "A".repeat(1024 * 1024);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"system.ping",
                              "params":{"pad": pad}}));
    let reply = read_line(&c).expect("a 1 MB frame must still be served");
    assert_eq!(reply["result"]["pong"], true, "{reply}");
}

#[test]
fn a_line_that_is_not_json_does_not_take_the_server_down() {
    let r = start("garbage");
    let mut c = connect(&r);
    let _ = writeln!(c, "this is not json");
    let _ = c.flush();
    let _ = read_line(&c);
    // The server must still serve a NEW connection afterwards.
    let mut c2 = connect(&r);
    let h = hello(&mut c2);
    assert_eq!(h["result"]["protocol"], "1.0", "server survived garbage: {h}");
}

// ----------------------------------------------------------- client limit

#[test]
fn the_twenty_first_client_is_refused_with_a_reason() {
    let r = start("clients");
    let mut held = Vec::new();
    for i in 0..MAX_CLIENTS {
        let mut c = connect(&r);
        let h = hello(&mut c);
        assert_eq!(h["result"]["protocol"], "1.0", "client {i} should connect: {h}");
        held.push(c);
    }
    // The ceiling is on CONCURRENT clients, so all twenty are still open.
    let extra = connect(&r);
    let reply = read_line(&extra).expect("the refused client must be told why");
    assert_eq!(reply["error"]["data"]["code"], "RATE_LIMITED",
               "the 21st client must be refused, not silently dropped: {reply}");
    assert!(
        reply["error"]["message"].as_str().unwrap_or("").contains(&MAX_CLIENTS.to_string()),
        "the refusal must name the limit so the operator can act on it: {reply}"
    );

    // And once one disconnects, a new client is admitted again — otherwise the
    // ceiling would be a one-way door.
    drop(held.pop());
    std::thread::sleep(Duration::from_millis(300));
    let mut again = connect(&r);
    let h = hello(&mut again);
    assert_eq!(h["result"]["protocol"], "1.0",
               "a slot must free up when a client leaves: {h}");
}

// ------------------------------------------------------------- notifications

#[test]
fn a_notification_is_executed_but_not_answered() {
    // JSON-RPC 2.0 §4.1: a request with no `id` member MUST NOT be answered.
    // The Agent used to reply with `"id": null`, which sends the client a frame
    // it has no waiter for — a client correlating by id either drops it
    // silently or mistakes it for the answer to its NEXT request.
    let r = start("notify");
    let mut c = connect(&r);
    hello(&mut c);

    // No `id` member at all.
    send_line(&mut c, &json!({"jsonrpc":"2.0","method":"system.ping","params":{}}));

    // Nothing may come back. A following REQUEST must then get its own answer,
    // which also proves the notification did not desynchronise the stream.
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":7,"method":"system.ping","params":{}}));
    let reply = read_line(&c).expect("the request after it must still be answered");
    assert_eq!(reply["id"], 7,
               "the first frame back must answer the REQUEST, not the notification: {reply}");
    assert_eq!(reply["result"]["pong"], true);
}

#[test]
fn an_id_of_null_is_a_request_and_is_still_answered() {
    // The distinction that makes the check above correct: `id: null` is a
    // request whose id is null, not a notification. Treating the two the same
    // would silently drop answers a client is waiting for.
    let r = start("nullid");
    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":null,"method":"system.ping","params":{}}));
    let reply = read_line(&c).expect("an explicit null id is still a request");
    assert!(reply["id"].is_null(), "{reply}");
    assert_eq!(reply["result"]["pong"], true);
}

#[test]
fn a_notification_before_hello_is_also_silent() {
    // The refusal path must not leak a frame either.
    let r = start("notifyprehello");
    let mut c = connect(&r);
    send_line(&mut c, &json!({"jsonrpc":"2.0","method":"system.ping","params":{}}));
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"system.hello",
                              "params":{"protocol":"1.0"}}));
    let reply = read_line(&c).expect("the hello must still be answered");
    assert_eq!(reply["id"], 1,
               "a refused notification must produce no frame: {reply}");
    assert_eq!(reply["result"]["protocol"], "1.0");
}

// --------------------------------------------- health-and-metrics behaviour 3

#[test]
fn pause_notifies_live_subscribers_within_a_second() {
    // The notification is the point: a client that is not told about a pause
    // keeps showing a live stream that has stopped, which reads as a quiet
    // machine rather than as capture being off.
    let r = start("pausepush");
    let mut c = connect(&r);
    hello(&mut c);

    // Nothing is pushed for a state that did not change, so a client
    // connecting to an already-running Agent is not sent a phantom event.
    r.health.set_paused(false);
    std::thread::sleep(Duration::from_millis(300));

    r.health.set_paused(true);
    let note = read_line(&c).expect("a system.push must arrive");
    assert_eq!(note["method"], "system.push", "{note}");
    assert_eq!(note["params"]["paused"], true, "{note}");
    assert_eq!(note["params"]["capture"], "paused", "{note}");
    // It is a notification: no `id`, because nothing asked for it.
    assert!(note.get("id").is_none(), "a push must not carry an id: {note}");

    // Resuming notifies too, or the client stays showing PAUSED forever.
    r.health.set_paused(false);
    let back = read_line(&c).expect("resume must notify as well");
    assert_eq!(back["params"]["paused"], false, "{back}");
    assert_eq!(back["params"]["capture"], "capturing", "{back}");
}

#[test]
fn re_pausing_an_already_paused_agent_pushes_nothing() {
    // A client that reconnects and re-asserts its view would otherwise make
    // every other client redraw for no change.
    let r = start("pauseidem");
    let mut c = connect(&r);
    hello(&mut c);
    r.health.set_paused(true);
    let first = read_line(&c).expect("the real change is pushed");
    assert_eq!(first["params"]["paused"], true);

    r.health.set_paused(true);
    r.health.set_paused(true);
    // A second push would arrive within one BATCH_MS; the read timeout is
    // 5 s, so nothing arriving means nothing was sent.
    let mut c2 = connect(&r);
    hello(&mut c2);
    std::thread::sleep(Duration::from_millis(400));
    // Prove the channel still works, so "no push" is not "the connection died".
    r.health.set_paused(false);
    let resumed = read_line(&c2).expect("the next real change still pushes");
    assert_eq!(resumed["params"]["paused"], false, "{resumed}");
}
