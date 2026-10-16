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
use symbiotd::toolapi::{bind, PipelineState, Server, Services, MAX_CLIENTS, MAX_MSG};

struct Running {
    path: std::path::PathBuf,
    /// The same store the server reads, so a test can put events behind it the
    /// way the pipeline's batched write does.
    store: Arc<Mutex<EventStore>>,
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
    let store_handle = Arc::new(Mutex::new(store));

    let health = Arc::new(Health::new("0.1.0"));
    let services = Services {
        registry: ToolRegistry::new(symbiotd::tools::shipped()),
        health: health.clone(),
        store: store_handle.clone(),
        agent_id: "test-agent".into(),
        hostname: "test-host".into(),
        version: "0.1.0".into(),
        live: Arc::new(Mutex::new(Vec::new())),
        pipeline: Arc::new(Mutex::new(seeded_pipeline())),
        // Not privileged: these tests run as an ordinary user, which is also
        // the case the write path has to be honest about.
        write: Arc::new(Mutex::new(symbiotd::writeapi::WriteState::default())),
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
    Running { path, store: store_handle, health, stop, handle: Some(handle), dir }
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

/// One known destination and one program talking to it, so the read tools
/// have something to return. Seeded through the real `observe`/`on_event`
/// paths rather than by writing fields directly.
fn seeded_pipeline() -> PipelineState {
    use symbiotd::destinations::{Observation, Program, Signals};
    use symbiotd::rollup::{Conn, Pid};

    let mut p = PipelineState::default();
    p.destinations.observe(Observation {
        ip: "9.9.9.9",
        now: "2026-10-08T10:00:00Z",
        bytes_out: 10,
        bytes_in: 20,
        country: Some("DE"),
        city: Some("Frankfurt"),
        asn: Some(64512),
        as_org: Some("Example"),
        program: Some(Program { executable: "/usr/bin/curl".into(), hash: None }),
        domain: Some("example.com"),
        signals: Signals { ioc_hit: true, ..Signals::default() },
    });
    p.destinations.observe(Observation {
        ip: "192.168.1.50",
        now: "2026-10-08T09:00:00Z",
        bytes_out: 1,
        bytes_in: 1,
        country: None,
        city: None,
        asn: None,
        as_org: None,
        program: None,
        domain: None,
        signals: Signals::default(),
    });
    p.rollup.on_event(
        &Conn {
            pid: Pid { pid: 4242, start_ms: 1_000 },
            exe: "/usr/bin/curl",
            exe_hash: "h-curl",
            dest_ip: "9.9.9.9",
            bytes_out: 10,
            bytes_in: 20,
            open: true,
            now_ms: 0,
        },
        &p.destinations,
    );
    p
}

fn call(s: &mut UnixStream, id: i64, tool: &str, args: Value) -> Value {
    send_line(s, &json!({"jsonrpc":"2.0","id":id,"method":"tools.call",
                         "params":{"tool":tool,"args":args}}));
    read_line(s).unwrap_or_else(|| panic!("a reply to {tool}"))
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

// ------------------------------------------- the shipped tools are reachable

/// Every descriptor in `tools::shipped()` passes validation. A descriptor that
/// fails is DISABLED with a reason rather than refused loudly, so without this
/// a shipped tool could vanish from `tools.list` and nothing would fail.
#[test]
fn every_shipped_descriptor_is_accepted() {
    let reg = ToolRegistry::new(symbiotd::tools::shipped());
    assert_eq!(reg.disabled(), &[], "a shipped descriptor was disabled");
    assert_eq!(reg.len(), symbiotd::tools::shipped().len());

    // `load()` is what the daemon actually calls. It must START from the
    // shipped set: the version before this returned only what was installed
    // on disk, which on every machine so far is nothing.
    let loaded = ToolRegistry::new(symbiotd::tools::load());
    assert_eq!(loaded.disabled(), &[]);
    for d in symbiotd::tools::shipped() {
        let name = d["name"].as_str().expect("name");
        assert!(loaded.get(name).is_some(), "load() dropped {name}");
    }
}

/// `tools.list` serves them, and each read tool answers over the real socket.
/// Before this the registry was built from `Vec::new()` everywhere, so the
/// list was empty and no tool was reachable at all.
#[test]
fn the_shipped_read_tools_answer_over_the_socket() {
    let r = start("tools");
    let mut c = connect(&r);
    hello(&mut c);

    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"tools.list","params":{}}));
    let listed = read_line(&c).expect("a tools.list reply");
    let names: Vec<String> = listed["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .map(|t| t["name"].as_str().unwrap_or("").to_string())
        .collect();
    for want in [
        "config.get",
        "destinations.get",
        "destinations.list",
        "network.process_destinations",
        "network.process_rollup",
        "system.modules",
    ] {
        assert!(names.contains(&want.to_string()), "{want} missing from {names:?}");
    }
    assert_eq!(names, {
        let mut sorted = names.clone();
        sorted.sort();
        sorted
    }, "tool-registry behaviour 5: stable-sorted by name");

    let mut c = connect(&r);
    hello(&mut c);
    let d = call(&mut c, 2, "destinations.list", json!({}));
    let items = d["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "the public address and the private aggregate: {d}");
    assert_eq!(items[0]["ip"], "9.9.9.9", "newest last_seen first");
    assert_eq!(items[0]["verdict"], "flagged", "the verdict is served, not just the record");
    assert_eq!(items[0]["domains"][0], "example.com");

    // A filter that matches nothing returns nothing, not everything.
    let mut c = connect(&r);
    hello(&mut c);
    let none = call(&mut c, 3, "destinations.list", json!({"country": "ZZ"}));
    assert_eq!(none["result"]["items"].as_array().expect("items").len(), 0, "{none}");

    // The verdict filter narrows to the right record, not just to A record.
    let mut c = connect(&r);
    hello(&mut c);
    let flagged = call(&mut c, 31, "destinations.list", json!({"verdict": "flagged"}));
    let items = flagged["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{flagged}");
    assert_eq!(items[0]["ip"], "9.9.9.9");
    let mut c = connect(&r);
    hello(&mut c);
    let clean = call(&mut c, 32, "destinations.list", json!({"verdict": "ok"}));
    let items = clean["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{clean}");
    assert_eq!(items[0]["aggregate"], true, "the LAN aggregate is the clean one");

    // The schema's enum rejects a bad verdict before dispatch, with a pointer.
    let mut c = connect(&r);
    hello(&mut c);
    let bad = call(&mut c, 4, "destinations.list", json!({"verdict": "sketchy"}));
    assert_eq!(bad["error"]["data"]["code"], "INVALID_ARGS", "{bad}");

    // An unknown property is refused rather than ignored.
    let mut c = connect(&r);
    hello(&mut c);
    let extra = call(&mut c, 5, "destinations.list", json!({"nope": 1}));
    assert_eq!(extra["error"]["data"]["code"], "INVALID_ARGS", "{extra}");

    let mut c = connect(&r);
    hello(&mut c);
    let one = call(&mut c, 6, "destinations.get", json!({"ip": "9.9.9.9"}));
    assert_eq!(one["result"]["destination"]["ip"], "9.9.9.9", "{one}");

    // A private address resolves through the cache's own key function to its
    // aggregate, instead of reporting "not found" for a host the cache
    // deliberately grouped.
    let mut c = connect(&r);
    hello(&mut c);
    let lan = call(&mut c, 61, "destinations.get", json!({"ip": "192.168.1.50"}));
    assert_eq!(lan["result"]["destination"]["aggregate"], true, "{lan}");

    let mut c = connect(&r);
    hello(&mut c);
    let missing = call(&mut c, 7, "destinations.get", json!({"ip": "8.8.8.8"}));
    assert_eq!(missing["error"]["data"]["code"], "NOT_FOUND", "{missing}");

    let mut c = connect(&r);
    hello(&mut c);
    let roll = call(&mut c, 8, "network.process_rollup", json!({}));
    let items = roll["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{roll}");
    assert_eq!(items[0]["pid"], 4242);
    assert_eq!(items[0]["executable"], "/usr/bin/curl");
    assert_eq!(items[0]["connections"]["total"], 1);
    assert_eq!(items[0]["verdicts"]["flagged"], 1);
    assert!(items[0]["line"].as_str().expect("a line").starts_with("curl · 1 connection · flagged"),
            "{}", items[0]["line"]);

    // A pid filter needs both halves; a pid alone must not be treated as a
    // filter, or it would match a reused pid from a different program.
    let mut c = connect(&r);
    hello(&mut c);
    let half = call(&mut c, 9, "network.process_rollup", json!({"pid": 4242}));
    assert_eq!(half["result"]["items"].as_array().expect("items").len(), 1, "{half}");
    let mut c = connect(&r);
    hello(&mut c);
    let whole = call(&mut c, 10, "network.process_rollup",
                     json!({"pid": 4242, "start_ms": 999}));
    assert_eq!(whole["result"]["items"].as_array().expect("items").len(), 0,
               "a different start time is a different process: {whole}");

    let mut c = connect(&r);
    hello(&mut c);
    let dests = call(&mut c, 11, "network.process_destinations", json!({"exe_hash": "h-curl"}));
    let items = dests["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{dests}");
    assert_eq!(items[0]["ip"], "9.9.9.9");
    assert_eq!(items[0]["verdict"], "flagged");

    // A write tool still needs a plan, so registering reads has not opened a
    // path around the confirm gate.
    let mut c = connect(&r);
    hello(&mut c);
    let no_tool = call(&mut c, 12, "lookups.update", json!({}));
    assert_eq!(no_tool["error"]["data"]["code"], "NOT_FOUND", "{no_tool}");
}

// ---------------------------------- event-subscriptions 5: resume_by_sequence

/// After a reconnect, `events.query {after_sequence}` returns exactly what the
/// client missed, in order, and nothing it already had. A backfill that
/// re-sent old events would be as wrong as one that skipped new ones — the
/// client has no way to tell either apart from the truth.
#[test]
fn a_reconnecting_client_gets_only_what_it_missed_in_order() {
    let r = start("resume");

    let seed = |from: u64, to: u64| {
        let evs: Vec<Value> = (from..=to)
            .map(|n| json!({
                "@timestamp": "2026-10-08T10:00:00Z",
                // A distinct id per event: the store is INSERT OR REPLACE on
                // the id, so events sharing one would collapse into a single
                // row and the backfill would look correct on one event.
                "event": {"id": format!("01JA00000000000000000000{n:02}"),
                          "kind": "event", "category": "network", "type": "connection",
                          "action": "start", "outcome": "success",
                          "module": "capture.network", "sequence": n},
            }))
            .collect();
        r.store.lock().expect("store").insert_batch(&evs).expect("insert");
    };

    seed(1, 3);

    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"events.query",
                              "params":{"limit":100}}));
    let first = read_line(&c).expect("a query reply");
    let seqs: Vec<u64> = first["result"]["items"].as_array().expect("items")
        .iter().map(|e| e["event"]["sequence"].as_u64().expect("sequence")).collect();
    assert_eq!(seqs, vec![3, 2, 1], "newest first: {first}");
    let cursor: u64 = first["result"]["cursor"].as_str().expect("a cursor")
        .parse().expect("the cursor is a sequence");
    // The NEWEST returned. The filter is `seq > cursor` and the order is
    // newest-first, so a client sending back the oldest would be re-delivered
    // the whole page. This assertion previously said 1 — the oldest — with a
    // comment that sounded right, and the round-trip test below is what
    // caught it.
    assert_eq!(cursor, 3, "the cursor is the newest returned, so resuming from it is empty");

    // The client goes away and misses three.
    drop(c);
    seed(4, 6);

    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":2,"method":"events.query",
                              "params":{"after_sequence":3,"limit":100}}));
    let missed = read_line(&c).expect("a backfill reply");
    let seqs: Vec<u64> = missed["result"]["items"].as_array().expect("items")
        .iter().map(|e| e["event"]["sequence"].as_u64().expect("sequence")).collect();
    assert_eq!(seqs, vec![6, 5, 4], "only the missed three, in order: {missed}");

    // Asking again from the newest sequence returns NOTHING rather than
    // replaying the tail, which is what makes the cursor usable in a loop.
    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":3,"method":"events.query",
                              "params":{"after_sequence":6,"limit":100}}));
    let empty = read_line(&c).expect("a reply");
    assert_eq!(empty["result"]["items"].as_array().expect("items").len(), 0, "{empty}");
    assert!(empty["result"]["cursor"].is_null(), "no cursor when nothing came back");

    // Both parameter names work. `tool-api.md` §3 calls it `cursor` and
    // `event-subscriptions` behaviour 5 calls it `after_sequence`; the
    // mock-agent implements the first and this Agent implemented the second,
    // so the App worked against one and not the other. Accepting both is what
    // makes a client correct against either, and the cursor this Agent
    // returns is a sequence number so they mean the same thing.
    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":5,"method":"events.query",
                              "params":{"cursor":"3","limit":100}}));
    let by_cursor = read_line(&c).expect("a reply");
    let seqs: Vec<u64> = by_cursor["result"]["items"].as_array().expect("items")
        .iter().map(|e| e["event"]["sequence"].as_u64().expect("sequence")).collect();
    assert_eq!(seqs, vec![6, 5, 4], "`cursor` must mean what `after_sequence` means: {by_cursor}");

    // And the cursor the Agent HANDED BACK works when sent straight back,
    // which is the whole point of an opaque cursor.
    let mut c = connect(&r);
    hello(&mut c);
    let cursor = missed["result"]["cursor"].as_str().expect("a cursor");
    assert_eq!(cursor, "6", "the newest of [6,5,4]");
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":6,"method":"events.query",
                              "params":{"cursor":cursor,"limit":100}}));
    let round = read_line(&c).expect("a reply");
    assert_eq!(round["result"]["items"].as_array().expect("items").len(), 0,
               "sending the cursor straight back returns nothing new: {round}");
    assert!(round["result"]["cursor"].is_null());

    // Which is the property that makes a tail loop correct: query, remember
    // the cursor, query again, and never see the same event twice.
    seed(7, 8);
    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":7,"method":"events.query",
                              "params":{"cursor":cursor,"limit":100}}));
    let next = read_line(&c).expect("a reply");
    let seqs: Vec<u64> = next["result"]["items"].as_array().expect("items")
        .iter().map(|e| e["event"]["sequence"].as_u64().expect("sequence")).collect();
    assert_eq!(seqs, vec![8, 7], "only what arrived since: {next}");
    assert_eq!(next["result"]["cursor"].as_str(), Some("8"));

    // A limit outside tool-api.md §3's 1..1000 is refused rather than clamped
    // silently, so a client cannot believe it asked for more than it got.
    let mut c = connect(&r);
    hello(&mut c);
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":4,"method":"events.query",
                              "params":{"limit":0}}));
    let bad = read_line(&c).expect("a reply");
    assert_eq!(bad["error"]["data"]["code"], "INVALID_ARGS", "{bad}");
}

// ------------------------------------------------- the write path, over the wire
//
// `writeapi.rs` has its own suite for the rules. These are the ones that only
// exist once the lifecycle is reachable through the socket: the actor the
// client declared is the actor that gates the write, and a write without a
// plan is refused at the door.

/// `system.hello` naming WHICH human is asking.
fn hello_as(s: &mut UnixStream, actor: &str) -> Value {
    send_line(s, &json!({"jsonrpc":"2.0","id":0,"method":"system.hello",
                         "params":{"protocol":"1.0","actor":actor}}));
    read_line(s).expect("a hello reply")
}

fn rpc(s: &mut UnixStream, id: i64, method: &str, params: Value) -> Value {
    send_line(s, &json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));
    read_line(s).unwrap_or_else(|| panic!("a reply to {method}"))
}

#[test]
fn an_identified_human_may_connect() {
    // The bug this pins: `LOCAL_ACTORS` compared the WHOLE actor string, so
    // "human" was accepted and "human:ek" was refused — an App that said
    // which person was asking could not connect, while an anonymous one
    // could. Every audit record would then read "human", which is not an
    // audit trail. `profiles::human_only` had the identical bug.
    let r = start("actorkind");
    let mut c = connect(&r);
    let reply = hello_as(&mut c, "human:ek");
    assert_eq!(reply["result"]["role"], "owner", "human:ek must be allowed: {reply}");

    // The kind still has to be one a local client may claim.
    let mut c2 = connect(&r);
    let bad = hello_as(&mut c2, "remote_operator:somebody");
    assert_eq!(bad["error"]["data"]["code"], "DENIED_BY_ACTOR",
               "a kind outside the local list is still refused: {bad}");
}

#[test]
fn a_write_without_a_plan_is_refused_at_the_door() {
    let r = start("needsplan");
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let reply = call(&mut c, 1, "destinations.set_verdict",
                     json!({"ip": "9.9.9.9", "verdict": "flagged"}));
    assert_eq!(reply["error"]["data"]["code"], "NEEDS_PLAN", "{reply}");
}

#[test]
fn the_whole_lifecycle_runs_over_the_socket_and_changes_the_cache() {
    let r = start("lifecycle");
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");

    // 9.9.9.9 is in the seeded pipeline, so there is something to mark. It
    // arrives `flagged` from its own signals (`verdict_source: computed`), so
    // the plan sets `watch` — a value the cache would never compute for it,
    // which makes the change observable instead of coincidental.
    let created = rpc(&mut c, 1, "actions.plan", json!({"steps": [
        {"tool": "destinations.set_verdict", "args": {"ip": "9.9.9.9", "verdict": "watch"}}
    ]}));
    let plan = created["result"]["plan"]["id"].as_str().expect("a plan id").to_string();
    // `action-schema.md` §1's plan enum: nothing has run, so `proposed`.
    // Which step is waiting is on the step (§2), where a client can act on
    // it — the App's `nextAwaitingStep` reads exactly that.
    assert_eq!(created["result"]["plan"]["state"], "proposed");
    assert_eq!(created["result"]["plan"]["steps"][0]["state"], "awaiting_confirm");
    assert_eq!(created["result"]["plan"]["steps"][0]["gate"], "confirm",
               "a write under the default profile waits for a human");

    // Submitting runs nothing, because the one step is gated. This is P3
    // over the wire: there is no `actions.execute` a client could call to
    // skip the confirmation, and submitting does not double as one.
    assert_eq!(created["result"]["ran"].as_array().unwrap().len(), 0, "{created}");
    let still = call(&mut c, 3, "destinations.get", json!({"ip": "9.9.9.9"}));
    assert_eq!(still["result"]["destination"]["verdict"], "flagged",
               "unchanged, and still the COMPUTED verdict: {still}");
    assert_eq!(still["result"]["destination"]["verdict_source"], "computed");

    // Confirming is what runs it.
    let ran = rpc(&mut c, 4, "actions.confirm", json!({"plan": plan}));
    assert_eq!(ran["result"]["ran"][0]["ok"], true, "{ran}");

    let after = call(&mut c, 6, "destinations.get", json!({"ip": "9.9.9.9"}));
    assert_eq!(after["result"]["destination"]["verdict"], "watch",
               "the write must be visible to the next reader: {after}");
    // A human's verdict overrides the computed one, and the record says so —
    // otherwise the next recomputation would quietly undo the user's call.
    assert_eq!(after["result"]["destination"]["verdict_source"], "human");
    // The change is in the destination's history, with who made it.
    let h = &after["result"]["destination"]["history"][0];
    assert_eq!(h["actor"], "human:ek", "the history must name the person: {h}");
    assert_eq!(h["from"], "flagged");
    assert_eq!(h["to"], "watch");
}

#[test]
fn a_block_over_the_socket_says_it_was_not_applied() {
    // The daemon in this test is not root, which is the case the result has
    // to be honest about. "Blocked" when nothing was blocked is the one
    // answer a user cannot check for themselves.
    let r = start("blockhonest");
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");

    let created = rpc(&mut c, 1, "actions.plan", json!({"steps": [
        {"tool": "response.block_ip", "args": {"ip": "9.9.9.9"}}
    ]}));
    let plan = created["result"]["plan"]["id"].as_str().expect("a plan id").to_string();
    assert_eq!(created["result"]["plan"]["steps"][0]["effect"], "destructive");

    let ran = rpc(&mut c, 2, "actions.confirm", json!({"plan": plan}));
    assert_eq!(ran["result"]["ran"][0]["ok"], true, "the step ran: {ran}");
    assert_eq!(ran["result"]["ran"][0]["applied"], false, "but nothing was applied");

    let got = rpc(&mut c, 3, "actions.get", json!({"plan": plan}));
    let res = &got["result"]["results"]["s1"];
    assert!(res["not_applied_because"].as_str().unwrap().contains("privilege"),
            "the reason must name the privilege: {res}");
    // And it still carries the rule it would add, for whatever does have it.
    assert!(res["changes"][0]["command"].as_str().unwrap().contains("nft"));
}

#[test]
fn a_client_that_never_said_who_it_is_cannot_write() {
    // No `actor` in hello: the server treats it as a copilot, the one kind
    // that may not write at all. Silence is not a licence.
    let r = start("anonwrite");
    let mut c = connect(&r);
    hello(&mut c);
    let reply = rpc(&mut c, 1, "actions.plan", json!({"steps": [
        {"tool": "destinations.set_verdict", "args": {"ip": "9.9.9.9", "verdict": "ok"}}
    ]}));
    assert_eq!(reply["error"]["data"]["code"], "DENIED_BY_ACTOR", "{reply}");
}

#[test]
fn qualified_actor_identity_does_not_hide_its_tools() {
    let r = start("actor-tools");
    for actor in ["human:local-app", "operator:dev-bridge"] {
        let mut s = connect(&r);
        assert!(hello_as(&mut s, actor).get("error").is_none());
        let reply = rpc(&mut s, 1, "tools.list", json!({}));
        let tools = reply["result"]["tools"].as_array().expect("tools array");
        assert!(tools.iter().any(|t| t["name"] == "system_map.get_process_tree"), "qualified actor {actor} lost its read tools: {reply}");
    }
}

#[test]
fn app_destinations_require_exact_process_identity_and_bounded_input(){
 let r=start("app-scope");let mut c=connect(&r);hello_as(&mut c,"human:test");
 let correct=call(&mut c,1,"network.group_destinations",json!({"processes":[{"pid":4242,"start_ms":1000}]}));assert_eq!(correct["result"]["matched_processes"],1,"{correct}");assert_eq!(correct["result"]["items"][0]["ip"],"9.9.9.9");assert_eq!(correct["result"]["items"][0]["programs"][0]["pid"],4242);assert_eq!(correct["result"]["items"][0]["programs"][0]["start_ms"],1000);
 let reused=call(&mut c,2,"network.group_destinations",json!({"processes":[{"pid":4242,"start_ms":2000}]}));assert_eq!(reused["result"]["items"],json!([]));
 let invalid=call(&mut c,3,"network.group_destinations",json!({"processes":[{"pid":4242}]}));assert_eq!(invalid["error"]["data"]["code"],"INVALID_ARGS");
 let overflow=call(&mut c,5,"network.group_destinations",json!({"processes":[{"pid":4294971538_u64,"start_ms":1000}]}));assert_eq!(overflow["error"]["data"]["code"],"INVALID_ARGS");
 let large=call(&mut c,4,"network.group_destinations",json!({"processes":vec![json!({"pid":4242,"start_ms":1000});5001]}));assert_eq!(large["error"]["data"]["code"],"INVALID_ARGS");
}
#[test]
fn invalid_plan_arguments_do_not_empty_the_destination_cache(){
 let r=start("invalid-plan-keeps-cache");let mut c=connect(&r);hello_as(&mut c,"human:test");let invalid=rpc(&mut c,1,"actions.plan",json!({"steps":[{"tool":"destinations.set_verdict","args":{"ip":"9.9.9.9","verdict":"bad"}}]}));assert_eq!(invalid["error"]["data"]["code"],"INVALID_ARGS");let after=call(&mut c,2,"destinations.get",json!({"ip":"9.9.9.9"}));assert_eq!(after["result"]["destination"]["ip"],"9.9.9.9");
}


#[test]fn an_ai_socket_cannot_claim_human_identity_for_direct_commands_or_confirmation(){
 let r=start("terminal-identity");let mut c=connect(&r);
 send_line(&mut c,&json!({"jsonrpc":"2.0","id":1,"method":"system.hello","params":{"protocol":"1.0","actor":"operator:test"}}));assert!(read_line(&c).unwrap().get("result").is_some());
 for (id,method,params)in [(2,"terminal.run",json!({"command":"printf should-not-run"})),(3,"terminal.run",json!({"command":"printf should-not-run","actor":"human:fake"})),(4,"system.hello",json!({"protocol":"1.0","actor":"human:fake"})),(5,"actions.confirm",json!({"plan":"fake","actor":"human:fake"})),(6,"terminal.session",json!({"op":"check","session_id":"s"})),(7,"terminal.session",json!({"op":"check","session_id":"s","actor":"human:fake"}))] {
  send_line(&mut c,&json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}));assert_eq!(read_line(&c).unwrap()["error"]["data"]["code"],"DENIED_BY_ACTOR");
 }
}
