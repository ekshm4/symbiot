//! The tool-API socket server, against a real socket.
//!
//! These cover the three `local-socket-server` behaviours that unit tests
//! could not reach, because they live in the connection loop rather than in
//! `dispatch`: the 4 MB frame cap, the rule that `system.hello` comes first,
//! and the 20-client ceiling. Each one is a refusal, and a refusal that
//! silently stopped working would look exactly like normal operation.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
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
    write: Arc<Mutex<symbiotd::writeapi::WriteState>>,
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

fn lookup_revision(r: &Running) -> u64 {
    let store = r.store.lock().unwrap();
    symbiotd::lookup_catalog::Catalog::load(&store.module("lookups")).unwrap().revision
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
    let write = Arc::new(Mutex::new(symbiotd::writeapi::WriteState::default()));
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
        write: write.clone(),
        docker_socket: Some(dir.join("docker.sock")),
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
    Running {
        path,
        store: store_handle,
        health,
        write,
        stop,
        handle: Some(handle),
        dir,
    }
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
        program: Some(Program {
            executable: "/usr/bin/curl".into(),
            hash: None,
        }),
        domain: Some("example.com"),
        signals: Signals {
            ioc_hit: true,
            ..Signals::default()
        },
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
            pid: Pid {
                pid: 4242,
                start_ms: 1_000,
            },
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
    send_line(
        s,
        &json!({"jsonrpc":"2.0","id":id,"method":"tools.call",
                         "params":{"tool":tool,"args":args}}),
    );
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
    send_line(
        s,
        &json!({"jsonrpc":"2.0","id":0,"method":"system.hello",
                         "params":{"protocol":"1.0"}}),
    );
    read_line(s).expect("a hello reply")
}

#[test]
fn hello_and_status_identify_the_linux_platform() {
    let r = start("platform");
    let mut c = connect(&r);
    let greeting = hello(&mut c);
    assert_eq!(greeting["result"]["agent"]["platform"], "linux");
    send_line(&mut c, &json!({"jsonrpc":"2.0","id":1,"method":"system.status","params":{}}));
    let status = read_line(&c).expect("status reply");
    assert_eq!(status["result"]["platform"], "linux");
    assert!(status["result"]["capabilities"]["sources"].is_array());
}

// ----------------------------------------------------------- dispatch rules

#[test]
fn a_method_before_hello_is_refused() {
    let r = start("prehello");
    let mut c = connect(&r);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"system.ping","params":{}}),
    );
    let reply = read_line(&c).expect("a reply");
    assert_eq!(
        reply["error"]["data"]["code"], "NOT_AUTHENTICATED",
        "ping before hello must be refused: {reply}"
    );
}

#[test]
fn hello_then_ping_works_and_hello_states_the_protocol() {
    let r = start("hello");
    let mut c = connect(&r);
    let h = hello(&mut c);
    assert_eq!(
        h["result"]["protocol"], "1.0",
        "hello must state the protocol: {h}"
    );
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"system.ping","params":{}}),
    );
    assert_eq!(read_line(&c).expect("pong")["result"]["pong"], true);
}

#[test]
fn a_protocol_other_than_1_is_refused_by_version_not_by_authentication() {
    let r = start("proto");
    let mut c = connect(&r);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":0,"method":"system.hello",
                              "params":{"protocol":"2.0"}}),
    );
    let reply = read_line(&c).expect("a reply");
    assert_eq!(
        reply["error"]["data"]["code"], "PROTOCOL_VERSION",
        "a wrong major must say so, not look like a missing handshake: {reply}"
    );
}

#[test]
fn an_unknown_method_is_not_found_rather_than_ignored() {
    let r = start("unknown");
    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"system.nope","params":{}}),
    );
    let reply = read_line(&c).expect("a reply");
    assert_eq!(
        reply["error"]["data"]["code"], "NOT_FOUND",
        "an unknown method must be refused, never silently accepted: {reply}"
    );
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
    assert!(
        line.len() > MAX_MSG,
        "the test's own frame must exceed the cap"
    );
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
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":2,"method":"system.ping","params":{}}),
    );
    assert!(
        read_line(&c).is_none(),
        "the connection must be closed after an oversized frame"
    );
}

#[test]
fn a_frame_just_under_the_cap_is_still_served() {
    // The complement, so the cap cannot be satisfied by refusing everything.
    let r = start("undercap");
    let mut c = connect(&r);
    hello(&mut c);
    let pad = "A".repeat(1024 * 1024);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"system.ping",
                              "params":{"pad": pad}}),
    );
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
    assert_eq!(
        h["result"]["protocol"], "1.0",
        "server survived garbage: {h}"
    );
}

// ----------------------------------------------------------- client limit

#[test]
fn the_twenty_first_client_is_refused_with_a_reason() {
    let r = start("clients");
    let mut held = Vec::new();
    for i in 0..MAX_CLIENTS {
        let mut c = connect(&r);
        let h = hello(&mut c);
        assert_eq!(
            h["result"]["protocol"], "1.0",
            "client {i} should connect: {h}"
        );
        held.push(c);
    }
    // The ceiling is on CONCURRENT clients, so all twenty are still open.
    let extra = connect(&r);
    let reply = read_line(&extra).expect("the refused client must be told why");
    assert_eq!(
        reply["error"]["data"]["code"], "RATE_LIMITED",
        "the 21st client must be refused, not silently dropped: {reply}"
    );
    assert_eq!(reply["error"]["data"]["outcome"], "not_admitted");
    assert_eq!(reply["error"]["data"]["retryable"], true);
    assert_eq!(reply["error"]["data"]["retry"], "after_backoff");
    assert!(
        reply["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains(&MAX_CLIENTS.to_string()),
        "the refusal must name the limit so the operator can act on it: {reply}"
    );

    // And once one disconnects, a new client is admitted again — otherwise the
    // ceiling would be a one-way door.
    drop(held.pop());
    std::thread::sleep(Duration::from_millis(300));
    let mut again = connect(&r);
    let h = hello(&mut again);
    assert_eq!(
        h["result"]["protocol"], "1.0",
        "a slot must free up when a client leaves: {h}"
    );
    let recovered = rpc(
        &mut again,
        2,
        "tools.call",
        json!({"tool":"system.modules","args":{}}),
    );
    assert!(
        recovered["result"].is_object(),
        "a read tool must work after load subsides: {recovered}"
    );
}

#[test]
fn overloaded_socket_cannot_admit_new_reliability_writes() {
    let r = start("new-tools-overload-matrix");
    let mut held = Vec::new();
    for _ in 0..MAX_CLIENTS {
        let mut client = connect(&r);
        assert_eq!(hello_as(&mut client, "human:local")["result"]["role"], "owner");
        held.push(client);
    }
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let cases = [
        ("content.import", json!({"trust":"unverified","content":{"schema_version":1,
            "kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z",
            "entries":[{"type":"ip","value":"203.0.113.6"}]}})),
        ("assessment.jobs.start", json!({})),
        ("vulnerability.evaluations.start", json!({})),
        ("config_check.runs.start", json!({})),
        ("lookups.update", json!({"name":"probe","kind":"ip","values":["203.0.113.9"]})),
        ("file.baseline.reconcile", json!({"roots":["/tmp"],"gap_detected":false})),
        ("file.baseline.stop_watching", json!({})),
        ("docker.reconcile", json!({"gap_detected":false})),
        ("docker.stop_watching", json!({})),
    ];
    for (tool, args) in cases {
        let mut extra = connect(&r);
        // Race a valid request against the admission refusal. The server may
        // have already closed the socket, so a failed client write is fine.
        let request = json!({"jsonrpc":"2.0","id":1,"method":"tools.call",
            "params":{"tool":tool,"args":args}});
        let _ = writeln!(extra, "{request}");
        let _ = extra.flush();
        let refused = read_line(&extra).expect("explicit load refusal");
        assert_eq!(refused["error"]["data"]["code"], "RATE_LIMITED", "{tool}: {refused}");
        assert_eq!(refused["error"]["data"]["outcome"], "not_admitted");
        assert_eq!(refused["error"]["data"]["retry"], "after_backoff");
    }
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    assert_eq!(lookup_revision(&r), 0, "overloaded_socket_cannot_admit_new_reliability_writes must not save lookups");
    assert!(symbiotd::assessment_jobs::list(
        &r.store.lock().unwrap().module("assessment.jobs")).unwrap().is_empty());
    assert_eq!(symbiotd::content_generations::status(
        &r.store.lock().unwrap().module("content.generations")).unwrap()["available"], false);
    assert_eq!(symbiotd::file_recovery::status(
        &r.store.lock().unwrap().module("file.baseline")).unwrap()["available"], false);
    assert_eq!(symbiotd::docker_recovery::status(
        &r.store.lock().unwrap().module("docker.inventory")).unwrap()["available"], false);
    // Existing admitted clients stay useful while new clients are refused.
    assert!(call(&mut held[0], 99, "assessment.status", json!({}))["result"].is_object());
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
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","method":"system.ping","params":{}}),
    );

    // Nothing may come back. A following REQUEST must then get its own answer,
    // which also proves the notification did not desynchronise the stream.
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":7,"method":"system.ping","params":{}}),
    );
    let reply = read_line(&c).expect("the request after it must still be answered");
    assert_eq!(
        reply["id"], 7,
        "the first frame back must answer the REQUEST, not the notification: {reply}"
    );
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
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":null,"method":"system.ping","params":{}}),
    );
    let reply = read_line(&c).expect("an explicit null id is still a request");
    assert!(reply["id"].is_null(), "{reply}");
    assert_eq!(reply["result"]["pong"], true);
}

#[test]
fn a_notification_before_hello_is_also_silent() {
    // The refusal path must not leak a frame either.
    let r = start("notifyprehello");
    let mut c = connect(&r);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","method":"system.ping","params":{}}),
    );
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"system.hello",
                              "params":{"protocol":"1.0"}}),
    );
    let reply = read_line(&c).expect("the hello must still be answered");
    assert_eq!(
        reply["id"], 1,
        "a refused notification must produce no frame: {reply}"
    );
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
    assert!(
        note.get("id").is_none(),
        "a push must not carry an id: {note}"
    );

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

    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"tools.list","params":{}}),
    );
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
        assert!(
            names.contains(&want.to_string()),
            "{want} missing from {names:?}"
        );
    }
    assert_eq!(
        names,
        {
            let mut sorted = names.clone();
            sorted.sort();
            sorted
        },
        "tool-registry behaviour 5: stable-sorted by name"
    );

    let mut c = connect(&r);
    hello(&mut c);
    let d = call(&mut c, 2, "destinations.list", json!({}));
    let items = d["result"]["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        2,
        "the public address and the private aggregate: {d}"
    );
    assert_eq!(items[0]["ip"], "9.9.9.9", "newest last_seen first");
    assert_eq!(
        items[0]["verdict"], "flagged",
        "the verdict is served, not just the record"
    );
    assert_eq!(items[0]["domains"][0], "example.com");

    // A filter that matches nothing returns nothing, not everything.
    let mut c = connect(&r);
    hello(&mut c);
    let none = call(&mut c, 3, "destinations.list", json!({"country": "ZZ"}));
    assert_eq!(
        none["result"]["items"].as_array().expect("items").len(),
        0,
        "{none}"
    );

    // The verdict filter narrows to the right record, not just to A record.
    let mut c = connect(&r);
    hello(&mut c);
    let flagged = call(
        &mut c,
        31,
        "destinations.list",
        json!({"verdict": "flagged"}),
    );
    let items = flagged["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{flagged}");
    assert_eq!(items[0]["ip"], "9.9.9.9");
    let mut c = connect(&r);
    hello(&mut c);
    let clean = call(&mut c, 32, "destinations.list", json!({"verdict": "ok"}));
    let items = clean["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{clean}");
    assert_eq!(
        items[0]["aggregate"], true,
        "the LAN aggregate is the clean one"
    );

    // The schema's enum rejects a bad verdict before dispatch, with a pointer.
    let mut c = connect(&r);
    hello(&mut c);
    let bad = call(
        &mut c,
        4,
        "destinations.list",
        json!({"verdict": "sketchy"}),
    );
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
    let lan = call(
        &mut c,
        61,
        "destinations.get",
        json!({"ip": "192.168.1.50"}),
    );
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
    assert!(
        items[0]["line"]
            .as_str()
            .expect("a line")
            .starts_with("curl · 1 connection · flagged"),
        "{}",
        items[0]["line"]
    );

    // A pid filter needs both halves; a pid alone must not be treated as a
    // filter, or it would match a reused pid from a different program.
    let mut c = connect(&r);
    hello(&mut c);
    let half = call(&mut c, 9, "network.process_rollup", json!({"pid": 4242}));
    assert_eq!(
        half["result"]["items"].as_array().expect("items").len(),
        1,
        "{half}"
    );
    let mut c = connect(&r);
    hello(&mut c);
    let whole = call(
        &mut c,
        10,
        "network.process_rollup",
        json!({"pid": 4242, "start_ms": 999}),
    );
    assert_eq!(
        whole["result"]["items"].as_array().expect("items").len(),
        0,
        "a different start time is a different process: {whole}"
    );

    let mut c = connect(&r);
    hello(&mut c);
    let dests = call(
        &mut c,
        11,
        "network.process_destinations",
        json!({"exe_hash": "h-curl"}),
    );
    let items = dests["result"]["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{dests}");
    assert_eq!(items[0]["ip"], "9.9.9.9");
    assert_eq!(items[0]["verdict"], "flagged");

    // A write tool still needs a plan, so registering reads has not opened a
    // path around the confirm gate.
    let mut c = connect(&r);
    hello(&mut c);
    let no_plan = call(&mut c, 12, "destinations.set_verdict",
        json!({"ip":"9.9.9.9","verdict":"watch"}));
    assert_eq!(no_plan["error"]["data"]["code"], "NEEDS_PLAN", "{no_plan}");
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
            .map(|n| {
                json!({
                    "@timestamp": "2026-10-08T10:00:00Z",
                    // A distinct id per event: the store is INSERT OR REPLACE on
                    // the id, so events sharing one would collapse into a single
                    // row and the backfill would look correct on one event.
                    "event": {"id": format!("01JA00000000000000000000{n:02}"),
                              "kind": "event", "category": "network", "type": "connection",
                              "action": "start", "outcome": "success",
                              "module": "capture.network", "sequence": n},
                })
            })
            .collect();
        r.store
            .lock()
            .expect("store")
            .insert_batch(&evs)
            .expect("insert");
    };

    seed(1, 3);

    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"events.query",
                              "params":{"limit":100}}),
    );
    let first = read_line(&c).expect("a query reply");
    let seqs: Vec<u64> = first["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|e| e["event"]["sequence"].as_u64().expect("sequence"))
        .collect();
    assert_eq!(seqs, vec![3, 2, 1], "newest first: {first}");
    let cursor: u64 = first["result"]["cursor"]
        .as_str()
        .expect("a cursor")
        .parse()
        .expect("the cursor is a sequence");
    // The NEWEST returned. The filter is `seq > cursor` and the order is
    // newest-first, so a client sending back the oldest would be re-delivered
    // the whole page. This assertion previously said 1 — the oldest — with a
    // comment that sounded right, and the round-trip test below is what
    // caught it.
    assert_eq!(
        cursor, 3,
        "the cursor is the newest returned, so resuming from it is empty"
    );

    // The client goes away and misses three.
    drop(c);
    seed(4, 6);

    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":2,"method":"events.query",
                              "params":{"after_sequence":3,"limit":100}}),
    );
    let missed = read_line(&c).expect("a backfill reply");
    let seqs: Vec<u64> = missed["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|e| e["event"]["sequence"].as_u64().expect("sequence"))
        .collect();
    assert_eq!(
        seqs,
        vec![6, 5, 4],
        "only the missed three, in order: {missed}"
    );

    // Asking again from the newest sequence returns NOTHING rather than
    // replaying the tail, which is what makes the cursor usable in a loop.
    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":3,"method":"events.query",
                              "params":{"after_sequence":6,"limit":100}}),
    );
    let empty = read_line(&c).expect("a reply");
    assert_eq!(
        empty["result"]["items"].as_array().expect("items").len(),
        0,
        "{empty}"
    );
    assert!(
        empty["result"]["cursor"].is_null(),
        "no cursor when nothing came back"
    );

    // Both parameter names work. `tool-api.md` §3 calls it `cursor` and
    // `event-subscriptions` behaviour 5 calls it `after_sequence`; the
    // mock-agent implements the first and this Agent implemented the second,
    // so the App worked against one and not the other. Accepting both is what
    // makes a client correct against either, and the cursor this Agent
    // returns is a sequence number so they mean the same thing.
    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":5,"method":"events.query",
                              "params":{"cursor":"3","limit":100}}),
    );
    let by_cursor = read_line(&c).expect("a reply");
    let seqs: Vec<u64> = by_cursor["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|e| e["event"]["sequence"].as_u64().expect("sequence"))
        .collect();
    assert_eq!(
        seqs,
        vec![6, 5, 4],
        "`cursor` must mean what `after_sequence` means: {by_cursor}"
    );

    // And the cursor the Agent HANDED BACK works when sent straight back,
    // which is the whole point of an opaque cursor.
    let mut c = connect(&r);
    hello(&mut c);
    let cursor = missed["result"]["cursor"].as_str().expect("a cursor");
    assert_eq!(cursor, "6", "the newest of [6,5,4]");
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":6,"method":"events.query",
                              "params":{"cursor":cursor,"limit":100}}),
    );
    let round = read_line(&c).expect("a reply");
    assert_eq!(
        round["result"]["items"].as_array().expect("items").len(),
        0,
        "sending the cursor straight back returns nothing new: {round}"
    );
    assert!(round["result"]["cursor"].is_null());

    // Which is the property that makes a tail loop correct: query, remember
    // the cursor, query again, and never see the same event twice.
    seed(7, 8);
    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":7,"method":"events.query",
                              "params":{"cursor":cursor,"limit":100}}),
    );
    let next = read_line(&c).expect("a reply");
    let seqs: Vec<u64> = next["result"]["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|e| e["event"]["sequence"].as_u64().expect("sequence"))
        .collect();
    assert_eq!(seqs, vec![8, 7], "only what arrived since: {next}");
    assert_eq!(next["result"]["cursor"].as_str(), Some("8"));

    // A limit outside tool-api.md §3's 1..1000 is refused rather than clamped
    // silently, so a client cannot believe it asked for more than it got.
    let mut c = connect(&r);
    hello(&mut c);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":4,"method":"events.query",
                              "params":{"limit":0}}),
    );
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
    send_line(
        s,
        &json!({"jsonrpc":"2.0","id":0,"method":"system.hello",
                         "params":{"protocol":"1.0","actor":actor}}),
    );
    read_line(s).expect("a hello reply")
}

fn rpc(s: &mut UnixStream, id: i64, method: &str, params: Value) -> Value {
    send_line(
        s,
        &json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}),
    );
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
    assert_eq!(
        reply["result"]["role"], "owner",
        "human:ek must be allowed: {reply}"
    );

    // The kind still has to be one a local client may claim.
    let mut c2 = connect(&r);
    let bad = hello_as(&mut c2, "remote_operator:somebody");
    assert_eq!(
        bad["error"]["data"]["code"], "DENIED_BY_ACTOR",
        "a kind outside the local list is still refused: {bad}"
    );
}

#[test]
fn a_write_without_a_plan_is_refused_at_the_door() {
    let r = start("needsplan");
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let reply = call(
        &mut c,
        1,
        "destinations.set_verdict",
        json!({"ip": "9.9.9.9", "verdict": "flagged"}),
    );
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
    let created = rpc(
        &mut c,
        1,
        "actions.plan",
        json!({"steps": [
            {"tool": "destinations.set_verdict", "args": {"ip": "9.9.9.9", "verdict": "watch"}}
        ]}),
    );
    let plan = created["result"]["plan"]["id"]
        .as_str()
        .expect("a plan id")
        .to_string();
    // `action-schema.md` §1's plan enum: nothing has run, so `proposed`.
    // Which step is waiting is on the step (§2), where a client can act on
    // it — the App's `nextAwaitingStep` reads exactly that.
    assert_eq!(created["result"]["plan"]["state"], "proposed");
    assert_eq!(
        created["result"]["plan"]["steps"][0]["state"],
        "awaiting_confirm"
    );
    assert_eq!(
        created["result"]["plan"]["steps"][0]["gate"], "confirm",
        "a write under the default profile waits for a human"
    );

    // Submitting runs nothing, because the one step is gated. This is P3
    // over the wire: there is no `actions.execute` a client could call to
    // skip the confirmation, and submitting does not double as one.
    assert_eq!(
        created["result"]["ran"].as_array().unwrap().len(),
        0,
        "{created}"
    );
    let still = call(&mut c, 3, "destinations.get", json!({"ip": "9.9.9.9"}));
    assert_eq!(
        still["result"]["destination"]["verdict"], "flagged",
        "unchanged, and still the COMPUTED verdict: {still}"
    );
    assert_eq!(still["result"]["destination"]["verdict_source"], "computed");

    // Confirming is what runs it.
    let ran = rpc(&mut c, 4, "actions.confirm", json!({"plan": plan}));
    assert_eq!(ran["result"]["ran"][0]["ok"], true, "{ran}");

    let after = call(&mut c, 6, "destinations.get", json!({"ip": "9.9.9.9"}));
    assert_eq!(
        after["result"]["destination"]["verdict"], "watch",
        "the write must be visible to the next reader: {after}"
    );
    // A human's verdict overrides the computed one, and the record says so —
    // otherwise the next recomputation would quietly undo the user's call.
    assert_eq!(after["result"]["destination"]["verdict_source"], "human");
    // The change is in the destination's history, with who made it.
    let h = &after["result"]["destination"]["history"][0];
    assert_eq!(
        h["actor"], "human:ek",
        "the history must name the person: {h}"
    );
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

    let created = rpc(
        &mut c,
        1,
        "actions.plan",
        json!({"steps": [
            {"tool": "response.block_ip", "args": {"ip": "9.9.9.9"}}
        ]}),
    );
    let plan = created["result"]["plan"]["id"]
        .as_str()
        .expect("a plan id")
        .to_string();
    assert_eq!(
        created["result"]["plan"]["steps"][0]["effect"],
        "destructive"
    );

    let ran = rpc(&mut c, 2, "actions.confirm", json!({"plan": plan}));
    assert_eq!(ran["result"]["ran"][0]["ok"], true, "the step ran: {ran}");
    assert_eq!(
        ran["result"]["ran"][0]["applied"], false,
        "but nothing was applied"
    );

    let got = rpc(&mut c, 3, "actions.get", json!({"plan": plan}));
    let res = &got["result"]["results"]["s1"];
    assert!(
        res["not_applied_because"]
            .as_str()
            .unwrap()
            .contains("privilege"),
        "the reason must name the privilege: {res}"
    );
    // And it still carries the rule it would add, for whatever does have it.
    assert!(res["changes"][0]["command"]
        .as_str()
        .unwrap()
        .contains("nft"));
}

#[test]
fn a_client_that_never_said_who_it_is_cannot_write() {
    // No `actor` in hello: the server treats it as a copilot, the one kind
    // that may not write at all. Silence is not a licence.
    let r = start("anonwrite");
    let mut c = connect(&r);
    hello(&mut c);
    let reply = rpc(
        &mut c,
        1,
        "actions.plan",
        json!({"steps": [
            {"tool": "destinations.set_verdict", "args": {"ip": "9.9.9.9", "verdict": "ok"}}
        ]}),
    );
    assert_eq!(reply["error"]["data"]["code"], "DENIED_BY_ACTOR", "{reply}");
}

#[test]
fn inventory_generation_is_atomic_and_freshness_is_visible() {
    let r = start("process-inventory-freshness");
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let first = call(&mut human, 1, "system_map.get_process_tree", json!({}));
    let second = call(&mut human, 2, "system_map.get_process_tree", json!({}));
    let a = &first["result"]["inventory"];
    let b = &second["result"]["inventory"];
    assert!(a["generation"].as_str().is_some(), "{first}");
    assert!(b["generation"].as_str().is_some(), "{second}");
    assert_ne!(a["generation"], b["generation"]);
    assert!(a["observed_at"].as_str().is_some(), "{first}");
    assert!(matches!(a["completeness"].as_str(), Some("complete" | "incomplete")), "{first}");
    assert!(a["skipped_unreadable"].as_u64().is_some(), "{first}");
    assert_eq!(a["item_count"], first["result"]["process_count"]);
    fn count_tree(nodes: &[Value]) -> u64 {
        nodes.iter().map(|node| {
            1 + node["children"].as_array().map_or(0, |children| count_tree(children))
        }).sum()
    }
    assert_eq!(
        a["item_count"].as_u64().unwrap(),
        count_tree(first["result"]["items"].as_array().unwrap()),
    );
}

#[test]
fn qualified_actor_identity_does_not_hide_its_tools() {
    let r = start("actor-tools");
    for actor in ["human:local-app", "operator:dev-bridge"] {
        let mut s = connect(&r);
        assert!(hello_as(&mut s, actor).get("error").is_none());
        let reply = rpc(&mut s, 1, "tools.list", json!({}));
        let tools = reply["result"]["tools"].as_array().expect("tools array");
        assert!(
            tools
                .iter()
                .any(|t| t["name"] == "system_map.get_process_tree"),
            "qualified actor {actor} lost its read tools: {reply}"
        );
    }
}

#[test]
fn app_destinations_require_exact_process_identity_and_bounded_input() {
    let r = start("app-scope");
    let mut c = connect(&r);
    hello_as(&mut c, "human:test");
    let correct = call(
        &mut c,
        1,
        "network.group_destinations",
        json!({"processes":[{"pid":4242,"start_ms":1000}]}),
    );
    assert_eq!(correct["result"]["matched_processes"], 1, "{correct}");
    assert_eq!(correct["result"]["items"][0]["ip"], "9.9.9.9");
    assert_eq!(correct["result"]["items"][0]["programs"][0]["pid"], 4242);
    assert_eq!(
        correct["result"]["items"][0]["programs"][0]["start_ms"],
        1000
    );
    let reused = call(
        &mut c,
        2,
        "network.group_destinations",
        json!({"processes":[{"pid":4242,"start_ms":2000}]}),
    );
    assert_eq!(reused["result"]["items"], json!([]));
    let invalid = call(
        &mut c,
        3,
        "network.group_destinations",
        json!({"processes":[{"pid":4242}]}),
    );
    assert_eq!(invalid["error"]["data"]["code"], "INVALID_ARGS");
    let overflow = call(
        &mut c,
        5,
        "network.group_destinations",
        json!({"processes":[{"pid":4294971538_u64,"start_ms":1000}]}),
    );
    assert_eq!(overflow["error"]["data"]["code"], "INVALID_ARGS");
    let large = call(
        &mut c,
        4,
        "network.group_destinations",
        json!({"processes":vec![json!({"pid":4242,"start_ms":1000});5001]}),
    );
    assert_eq!(large["error"]["data"]["code"], "INVALID_ARGS");
}
#[test]
fn invalid_plan_arguments_do_not_empty_the_destination_cache() {
    let r = start("invalid-plan-keeps-cache");
    let mut c = connect(&r);
    hello_as(&mut c, "human:test");
    let invalid = rpc(
        &mut c,
        1,
        "actions.plan",
        json!({"steps":[{"tool":"destinations.set_verdict","args":{"ip":"9.9.9.9","verdict":"bad"}}]}),
    );
    assert_eq!(invalid["error"]["data"]["code"], "INVALID_ARGS");
    let after = call(&mut c, 2, "destinations.get", json!({"ip":"9.9.9.9"}));
    assert_eq!(after["result"]["destination"]["ip"], "9.9.9.9");
}

#[test]
fn an_ai_socket_cannot_claim_human_identity_for_direct_commands_or_confirmation() {
    let r = start("terminal-identity");
    let mut c = connect(&r);
    send_line(
        &mut c,
        &json!({"jsonrpc":"2.0","id":1,"method":"system.hello","params":{"protocol":"1.0","actor":"operator:test"}}),
    );
    assert!(read_line(&c).unwrap().get("result").is_some());
    for (id, method, params) in [
        (
            2,
            "terminal.run",
            json!({"command":"printf should-not-run"}),
        ),
        (
            3,
            "terminal.run",
            json!({"command":"printf should-not-run","actor":"human:fake"}),
        ),
        (
            4,
            "system.hello",
            json!({"protocol":"1.0","actor":"human:fake"}),
        ),
        (
            5,
            "actions.confirm",
            json!({"plan":"fake","actor":"human:fake"}),
        ),
        (
            6,
            "terminal.session",
            json!({"op":"check","session_id":"s"}),
        ),
        (
            7,
            "terminal.session",
            json!({"op":"check","session_id":"s","actor":"human:fake"}),
        ),
    ] {
        send_line(
            &mut c,
            &json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}),
        );
        assert_eq!(
            read_line(&c).unwrap()["error"]["data"]["code"],
            "DENIED_BY_ACTOR"
        );
    }
}

#[test]
fn inventory_scan_admission_is_local_human_only_and_audited() {
    let r = start("assessment-human");
    let mut human = connect(&r);
    hello_as(&mut human, "human:ek");
    let admitted = rpc(
        &mut human,
        1,
        "tools.call",
        json!({
            "actor":"human:ek", "tool":"assessment.jobs.start", "args":{}
        }),
    );
    assert!(
        admitted["result"]["job"]["id"].as_str().is_some(),
        "{admitted}"
    );
    assert_eq!(admitted["result"]["job"]["assessment"], "inventory_only");
    assert!(r.store.lock().unwrap().audit_count().unwrap() >= 1);

    let r2 = start("assessment-operator");
    let mut operator = connect(&r2);
    hello_as(&mut operator, "operator:automation");
    let refused = rpc(
        &mut operator,
        2,
        "tools.call",
        json!({
            "actor":"operator:automation", "tool":"assessment.jobs.start", "args":{}
        }),
    );
    assert_eq!(refused["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert_eq!(
        symbiotd::assessment_jobs::list(&r2.store.lock().unwrap().module("assessment.jobs"))
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn package_inventory_job_is_durable_evidence_but_not_a_vulnerability_pass() {
    let r = start("package-inventory-job");
    let mut operator = connect(&r);
    hello_as(&mut operator, "operator:automation");
    let denied = call(&mut operator, 0, "assessment.jobs.start",
        json!({"kind":"package_inventory"}));
    assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert!(symbiotd::assessment_jobs::list(
        &r.store.lock().unwrap().module("assessment.jobs")).unwrap().is_empty());
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let started = call(&mut human, 1, "assessment.jobs.start",
        json!({"kind":"package_inventory"}));
    let id = started["result"]["job"]["id"].as_str().expect("job id").to_owned();
    assert_eq!(started["result"]["job"]["kind"], "package_inventory");
    let total = started["result"]["job"]["total"].as_u64().unwrap();
    assert!(total <= symbiotd::package_inventory::MAX_PACKAGES as u64);
    let mut job = started["result"]["job"].clone();
    for request_id in 2..110 {
        if job["state"] == "completed" || job["state"] == "failed" { break; }
        let reply = call(&mut human, request_id, "assessment.jobs.get", json!({"id":id}));
        job = reply["result"]["job"].clone();
    }
    assert_eq!(job["state"], "completed", "{job}");
    assert_eq!(job["processed"], job["total"]);
    if job["source_completeness"] == "complete" {
        assert!(total > 0, "a complete installed-package inventory cannot be empty");
        assert_eq!(job["result_completeness"], "complete");
    } else {
        assert_eq!(job["result_completeness"], "incomplete");
        assert!(job["source_reason"].as_str().is_some());
    }
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
        "generated_at":"2026-10-20T00:00:00Z","entries":[{"package":"demo",
        "ecosystem":"apt","version_range":"<2.0","advisory":"TEST-1","severity":"high"}]});
    assert_eq!(call(&mut human, 110, "content.import",
        json!({"trust":"unverified","content":feed}))["result"]["trust"], "unverified");
    let status = call(&mut human, 111, "assessment.status", json!({}));
    assert_eq!(status["result"]["package_inventory"]["job"]["id"], id);
    assert_eq!(status["result"]["package_inventory"]["counts_as_pass"], false);
    assert!(status["result"]["inventory"]["job"].is_null(),
        "package evidence must not replace the process inventory");
    assert_eq!(status["result"]["checks"][1]["status"], "unknown");
    assert_eq!(status["result"]["vulnerability_content"]["consumed"], false);
    assert!(r.store.lock().unwrap().audit_count().unwrap() >= 1);
}

#[test]
fn saved_vulnerability_evaluation_resumes_and_reports_findings_without_a_pass() {
    let r = start("vulnerability-evaluation");
    let package_job_id = {
        let guard = r.store.lock().unwrap();
        let module = guard.module("assessment.jobs");
        let job = symbiotd::assessment_jobs::start_kind(&module,
            &symbiotd::normalize::now_rfc3339(),
            &[json!({"package":"demo","version":"1:2.0~rc1-1",
                "architecture":"amd64","ecosystem":"apt"})], true,
            &symbiotd::normalize::now_rfc3339(), "package_inventory", None, 0).unwrap();
        let id = job["id"].as_str().unwrap().to_owned();
        assert_eq!(symbiotd::assessment_jobs::advance(&module, &id,
            &symbiotd::normalize::now_rfc3339()).unwrap()["state"], "completed");
        id
    };
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
        "generated_at":chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),"entries":[
            {"package":"demo","ecosystem":"apt","version_range":"<1:2.0-1",
                "advisory":"TEST-1","severity":"high","summary":"Update demo."}]});
    let imported = call(&mut human, 1, "content.import",
        json!({"trust":"unverified","content":feed}));
    assert_eq!(imported["result"]["trust"], "unverified", "{imported}");
    let admitted = call(&mut human, 2, "vulnerability.evaluations.start", json!({}));
    let id = admitted["result"]["evaluation"]["id"].as_str().expect("saved evaluation ID");
    assert_eq!(admitted["result"]["evaluation"]["state"], "queued");
    assert_eq!(admitted["result"]["evaluation"]["package_job_id"], package_job_id);
    {
        let guard = r.store.lock().unwrap();
        let module = guard.module("vulnerability.evaluations");
        assert_eq!(symbiotd::vulnerability_evaluation::begin(&module,id,
            &symbiotd::normalize::now_rfc3339()).unwrap()["state"], "running");
    }
    let result = call(&mut human, 3, "vulnerability.evaluations.get", json!({"id":id}));
    assert_eq!(result["result"]["evaluation"]["state"], "completed", "{result}");
    assert_eq!(result["result"]["evaluation"]["status"], "findings");
    assert_eq!(result["result"]["evaluation"]["matched_count"], 1);
    assert_eq!(result["result"]["evaluation"]["counts_as_pass"], false);
    let status = call(&mut human, 4, "assessment.status", json!({}));
    assert_eq!(status["result"]["checks"][0]["status"], "unknown");
    assert_eq!(status["result"]["checks"][1]["status"], "findings");
    assert_eq!(status["result"]["checks"][1]["counts_as_pass"], false);
    assert_eq!(status["result"]["vulnerability_content"]["consumed"], true);
    assert_eq!(status["result"]["vulnerability_evaluation"]["current"], true);
    let listing = call(&mut human, 5, "vulnerability.evaluations.list", json!({}));
    assert_eq!(listing["result"]["evaluations"][0]["id"], id);
    r.store.lock().unwrap().module("assessment.jobs")
        .delete(&format!("source:{package_job_id}")).unwrap();
    let missing = call(&mut human, 6, "assessment.status", json!({}));
    assert_eq!(missing["result"]["package_inventory"]["freshness"], "incomplete");
    assert_eq!(missing["result"]["vulnerability_evaluation"]["current"], false);
    assert_eq!(missing["result"]["checks"][1]["status"], "unknown");
    assert!(r.store.lock().unwrap().audit_count().unwrap() >= 2);
}

#[test]
fn vulnerability_preview_matches_saved_apt_evidence_without_claiming_a_pass() {
    let r = start("vulnerability-preview");
    let job_id = {
        let guard = r.store.lock().unwrap();
        let module = guard.module("assessment.jobs");
        let job = symbiotd::assessment_jobs::start_kind(&module,
            "2026-10-20T10:00:00Z",
            &[json!({"package":"demo","version":"1:2.0~rc1-1",
                "architecture":"amd64","ecosystem":"apt"})],
            true, "2026-10-20T10:00:00Z", "package_inventory", None, 0).unwrap();
        let id = job["id"].as_str().unwrap().to_owned();
        assert_eq!(symbiotd::assessment_jobs::advance(&module, &id,
            "2026-10-20T10:00:01Z").unwrap()["state"], "completed");
        id
    };
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
        "generated_at":"2026-10-20T00:00:00Z","entries":[
            {"package":"demo","ecosystem":"apt","version_range":"<1:2.0-1",
                "advisory":"TEST-1","severity":"high","summary":"Update demo."}]});
    assert_eq!(call(&mut human, 1, "content.import",
        json!({"trust":"unverified","content":feed}))["result"]["trust"], "unverified");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let result = call(&mut human, 2, "vulnerability.preview", json!({}));
    assert_eq!(result["result"]["available"], true, "{result}");
    assert_eq!(result["result"]["package_job_id"], job_id);
    assert_eq!(result["result"]["trust"], "unverified");
    assert_eq!(result["result"]["matched_count"], 1);
    assert_eq!(result["result"]["findings"][0]["advisory"], "TEST-1");
    assert_eq!(result["result"]["side_effects"], false);
    assert_eq!(result["result"]["counts_as_pass"], false);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    let status = call(&mut human, 3, "assessment.status", json!({}));
    assert_eq!(status["result"]["checks"][1]["status"], "unknown");
    assert_eq!(status["result"]["vulnerability_content"]["consumed"], false);
}

#[test]
fn vulnerability_preview_releases_store_during_version_comparisons() {
    let r = start("vulnerability-preview-lock");
    {
        let guard = r.store.lock().unwrap();
        let module = guard.module("assessment.jobs");
        let job = symbiotd::assessment_jobs::start_kind(&module,
            "2026-10-20T10:00:00Z",
            &[json!({"package":"demo","version":"1.0","architecture":"amd64","ecosystem":"apt"})],
            true, "2026-10-20T10:00:00Z", "package_inventory", None, 0).unwrap();
        let id = job["id"].as_str().unwrap();
        assert_eq!(symbiotd::assessment_jobs::advance(&module, id,
            "2026-10-20T10:00:01Z").unwrap()["state"], "completed");
    }
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let entries: Vec<Value> = (0..symbiotd::vulnerability_preview::MAX_COMPARISONS)
        .map(|n| json!({"package":"demo","ecosystem":"apt","version_range":"<2.0",
            "advisory":format!("TEST-{n}"),"severity":"low"}))
        .collect();
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
        "generated_at":"2026-10-20T00:00:00Z","entries":entries});
    assert_eq!(call(&mut human, 1, "content.import",
        json!({"trust":"unverified","content":feed}))["result"]["trust"], "unverified");

    let mut preview_client = connect(&r);
    hello_as(&mut preview_client, "human:local");
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let preview_thread = std::thread::spawn(move || {
        send_line(&mut preview_client, &json!({"jsonrpc":"2.0","id":2,
            "method":"tools.call","params":{"tool":"vulnerability.preview","args":{}}}));
        started_tx.send(()).unwrap();
        read_line(&preview_client).expect("preview reply")
    });
    started_rx.recv_timeout(Duration::from_secs(2)).unwrap();
    std::thread::sleep(Duration::from_millis(30));
    assert!(!preview_thread.is_finished(), "the bounded comparison should still be running");
    assert!(r.store.try_lock().is_ok(), "the store must be available during dpkg comparisons");
    let preview = preview_thread.join().unwrap();
    assert_eq!(preview["result"]["comparisons"], symbiotd::vulnerability_preview::MAX_COMPARISONS);
    assert_eq!(preview["result"]["counts_as_pass"], false);
}

#[test]
fn new_write_tools_reject_malformed_arguments_before_any_side_effect() {
    let r = start("new-write-malformed-matrix");
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let cases = [
        ("content.import", json!({"unexpected":true})),
        ("assessment.jobs.start", json!({"unexpected":true})),
        ("vulnerability.evaluations.start", json!({"unexpected":true})),
        ("config_check.runs.start", json!({"unexpected":true})),
        ("lookups.update", json!({"unexpected":true})),
        ("file.baseline.reconcile", json!({"unexpected":true})),
        ("file.baseline.stop_watching", json!({"unexpected":true})),
        ("docker.reconcile", json!({"unexpected":true})),
        ("docker.stop_watching", json!({"unexpected":true})),
    ];
    for (index, (tool, args)) in cases.into_iter().enumerate() {
        let reply = rpc(
            &mut human,
            index as i64 + 1,
            "tools.call",
            json!({"tool":tool,"args":args}),
        );
        assert_eq!(
            reply["error"]["data"]["code"], "INVALID_ARGS",
            "{tool} should reject unknown arguments"
        );
    }
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    assert_eq!(lookup_revision(&r), 0, "new_write_tools_reject_malformed_arguments_before_any_side_effect must not save lookups");
    assert_eq!(
        symbiotd::assessment_jobs::list(&r.store.lock().unwrap().module("assessment.jobs"))
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        symbiotd::content_generations::status(
            &r.store.lock().unwrap().module("content.generations")
        )
        .unwrap()["available"],
        false
    );
    assert_eq!(
        symbiotd::file_recovery::status(&r.store.lock().unwrap().module("file.baseline")).unwrap()
            ["available"],
        false
    );
    assert_eq!(
        symbiotd::docker_recovery::status(&r.store.lock().unwrap().module("docker.inventory"))
            .unwrap()["available"],
        false
    );
}

#[test]
fn new_write_tools_refuse_nonhuman_actors_without_side_effects() {
    let r = start("new-write-denial-matrix");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let cases = [
        ("content.import", json!({"trust":"unverified","content":{}})),
        ("assessment.jobs.start", json!({})),
        ("vulnerability.evaluations.start", json!({})),
        ("config_check.runs.start", json!({})),
        ("lookups.update", json!({"name":"probe","kind":"ip","values":["203.0.113.9"]})),
        ("file.baseline.reconcile", json!({"roots":["/tmp"],"gap_detected":false})),
        ("file.baseline.stop_watching", json!({})),
        ("docker.reconcile", json!({"gap_detected":false})),
        ("docker.stop_watching", json!({})),
    ];
    for actor in ["operator:automation", "copilot:assistant"] {
        let mut client = connect(&r);
        hello_as(&mut client, actor);
        for (index, (tool, args)) in cases.iter().enumerate() {
            let reply = rpc(
                &mut client,
                index as i64 + 1,
                "tools.call",
                json!({"actor":actor,"tool":tool,"args":args}),
            );
            assert_eq!(
                reply["error"]["data"]["code"],
                "DENIED_BY_ACTOR",
                "{actor} must not execute {tool}: {reply}"
            );
            assert_eq!(reply["error"]["data"]["outcome"], "not_admitted");
            assert_eq!(reply["error"]["data"]["retry"], "never");
        }
    }
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    assert_eq!(lookup_revision(&r), 0, "new_write_tools_refuse_nonhuman_actors_without_side_effects must not save lookups");
    assert!(
        symbiotd::assessment_jobs::list(&r.store.lock().unwrap().module("assessment.jobs"))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        symbiotd::content_generations::status(
            &r.store.lock().unwrap().module("content.generations")
        )
        .unwrap()["available"],
        false
    );
    assert_eq!(
        symbiotd::file_recovery::status(&r.store.lock().unwrap().module("file.baseline"))
            .unwrap()["available"],
        false
    );
    assert_eq!(
        symbiotd::docker_recovery::status(&r.store.lock().unwrap().module("docker.inventory"))
            .unwrap()["available"],
        false
    );
}

fn complete_write_then_lose_reply(r: &Running, tool: &str, args: Value) {
    let mut client = connect(r);
    hello_as(&mut client, "human:local");
    let guard = r.store.lock().unwrap();
    send_line(&mut client, &json!({"jsonrpc":"2.0","id":1,"method":"tools.call",
        "params":{"tool":tool,"args":args}}));
    drop(client);
    drop(guard);
}

fn wait_for_durable_state(mut ready: impl FnMut() -> bool) {
    for _ in 0..150 {
        if ready() { return; }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("a disconnected complete request did not reach a durable state");
}

#[test]
fn completed_lookup_update_survives_lost_reply_with_encrypted_state() {
    let r = start("lookup-lost-reply");
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "lookups.update",
        json!({"name":"trusted_ips","kind":"ip","values":["203.0.113.9"]}));
    wait_for_durable_state(|| lookup_revision(&r) == 1
        && r.store.lock().unwrap().audit_count().unwrap() > before_audit);
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    let summary = call(&mut fresh, 2, "lookups.list", json!({}));
    assert_eq!(summary["result"]["revision"], 1);
    assert_eq!(summary["result"]["lists"][0]["name"], "trusted_ips");
    assert_eq!(summary["result"]["lists"][0]["count"], 1);
    let key = store::load_or_create_key(&r.dir.join("key")).unwrap();
    let reopened = EventStore::open(&r.dir.join("events.db"), &key).unwrap();
    let catalog = symbiotd::lookup_catalog::Catalog::load(&reopened.module("lookups")).unwrap();
    assert_eq!(catalog.revision, 1);
    assert!(catalog.service().contains("trusted_ips", "203.0.113.9"));
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit + 1);
}

#[test]
fn fully_framed_scan_write_survives_lost_reply_as_durable_evidence() {
    let r = start("scan-lost-reply");
    let mut client = connect(&r);
    hello_as(&mut client, "human:local");
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let guard = r.store.lock().unwrap();
    send_line(&mut client, &json!({"jsonrpc":"2.0","id":1,"method":"tools.call",
        "params":{"tool":"assessment.jobs.start","args":{}}}));
    // The complete frame has entered the socket, but the store lock delays
    // admission until after the client disappears. Losing a reply is not a
    // cancellation or permission to retry this write blindly.
    drop(client);
    drop(guard);
    let mut jobs = Vec::new();
    for _ in 0..100 {
        jobs = symbiotd::assessment_jobs::list(
            &r.store.lock().unwrap().module("assessment.jobs")).unwrap();
        if jobs.len() == 1 && r.store.lock().unwrap().audit_count().unwrap() == before_audit + 1 { break; }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(jobs.len(), 1, "the admitted write must remain discoverable");
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit + 1);
    let mut recovered = connect(&r);
    hello_as(&mut recovered, "human:local");
    let listed = call(&mut recovered, 2, "assessment.jobs.list", json!({}));
    assert_eq!(listed["result"]["jobs"].as_array().map(Vec::len), Some(1));
}

#[test]
fn completed_content_import_survives_a_lost_reply_and_is_readable_again() {
    let r = start("content-lost-reply");
    let before = r.store.lock().unwrap().audit_count().unwrap();
    let feed = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0",
        "generated_at":chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "entries":[{"type":"ip","value":"203.0.113.9"}]});
    complete_write_then_lose_reply(&r, "content.import",
        json!({"trust":"unverified","content":feed}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        symbiotd::content_generations::status(&guard.module("content.generations"))
            .unwrap()["available"] == true && guard.audit_count().unwrap() > before
    });
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    let observed = call(&mut fresh, 2, "content.status", json!({}));
    assert_eq!(observed["result"]["available"], true);
    assert_eq!(observed["result"]["trust"], "unverified");
}

#[test]
fn completed_saved_vulnerability_review_survives_a_lost_reply() {
    let r = start("vulnerability-lost-reply");
    {
        let guard = r.store.lock().unwrap();
        let module = guard.module("assessment.jobs");
        let now = symbiotd::normalize::now_rfc3339();
        let job = symbiotd::assessment_jobs::start_kind(&module, &now,
            &[json!({"package":"demo","version":"1.0","architecture":"amd64","ecosystem":"apt"})],
            true, &now, "package_inventory", None, 0).unwrap();
        symbiotd::assessment_jobs::advance(&module, job["id"].as_str().unwrap(), &now).unwrap();
    }
    let mut setup = connect(&r);
    hello_as(&mut setup, "human:local");
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
        "generated_at":chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
        "entries":[{"package":"demo","ecosystem":"apt","version_range":"<2.0",
            "advisory":"TEST-1","severity":"high"}]});
    assert_eq!(call(&mut setup, 1, "content.import",
        json!({"trust":"unverified","content":feed}))["result"]["trust"], "unverified");
    let before = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "vulnerability.evaluations.start", json!({}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        !symbiotd::vulnerability_evaluation::list(&guard.module("vulnerability.evaluations"))
            .unwrap().is_empty() && guard.audit_count().unwrap() > before
    });
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    let observed = call(&mut fresh, 2, "vulnerability.evaluations.list", json!({}));
    assert_eq!(observed["result"]["evaluations"].as_array().unwrap().len(), 1);
    assert_eq!(observed["result"]["evaluations"][0]["counts_as_pass"], false);
}

#[test]
fn completed_file_reconcile_and_stop_survive_lost_replies() {
    let r = start("file-lost-replies");
    let root = r.dir.join("selected");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("note.txt"), "only metadata is read").unwrap();
    let before = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "file.baseline.reconcile",
        json!({"roots":[root.display().to_string()],"gap_detected":false}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        symbiotd::file_recovery::status(&guard.module("file.baseline"))
            .unwrap()["available"] == true && guard.audit_count().unwrap() > before
    });
    let after_reconcile = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "file.baseline.stop_watching", json!({}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        symbiotd::file_recovery::status(&guard.module("file.baseline"))
            .unwrap()["available"] == false && guard.audit_count().unwrap() > after_reconcile
    });
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    assert_eq!(call(&mut fresh, 2, "file.baseline.status", json!({}))["result"]["available"], false);
}

#[test]
fn completed_docker_reconcile_survives_a_lost_reply_with_a_real_local_engine_socket() {
    let r = start("docker-reconcile-lost-reply");
    let socket = r.dir.join("docker.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let engine = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        loop {
            line.clear();
            reader.read_line(&mut line).unwrap();
            if line == "\r\n" { break; }
        }
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]").unwrap();
    });
    let before = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "docker.reconcile", json!({"gap_detected":false}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        symbiotd::docker_recovery::status(&guard.module("docker.inventory"))
            .unwrap()["available"] == true && guard.audit_count().unwrap() > before
    });
    engine.join().unwrap();
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    let observed = call(&mut fresh, 2, "docker.status", json!({}));
    assert_eq!(observed["result"]["available"], true);
    assert_eq!(observed["result"]["count"], 0);
    let saved = r.store.lock().unwrap().module("docker.inventory").get("active").unwrap().unwrap();
    assert_eq!(saved["uncertain"], false, "the bounded Engine snapshot was complete");
    assert_eq!(observed["result"]["uncertain"],
        !observed["result"]["daemon_available"].as_bool().unwrap(),
        "a daemon lost after the snapshot makes current coverage uncertain");
}

#[test]
fn completed_docker_stop_survives_a_lost_reply_without_cloning_inventory() {
    let r = start("docker-stop-lost-reply");
    {
        let guard = r.store.lock().unwrap();
        guard.module("docker.inventory").put("active",
            &json!({"generation":"seeded","containers":{},"count":0})).unwrap();
    }
    let before = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "docker.stop_watching", json!({}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        symbiotd::docker_recovery::status(&guard.module("docker.inventory"))
            .unwrap()["available"] == false && guard.audit_count().unwrap() > before
    });
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    assert_eq!(call(&mut fresh, 2, "docker.status", json!({}))["result"]["available"], false);
}

#[test]
fn reliability_reads_have_framed_authorized_replies() {
    let r = start("new-read-authorized-matrix");
    let cases = [
        ("rules.replay", json!({"limit":1})),
        ("content.status", json!({})),
        ("lookups.list", json!({})),
        ("docker.status", json!({})),
        ("file.baseline.status", json!({})),
        ("assessment.status", json!({})),
        ("assessment.jobs.list", json!({})),
        ("assessment.jobs.get", json!({"id":"missing"})),
        ("vulnerability.preview", json!({})),
        ("config_check.preview", json!({})),
        ("config_check.runs.list", json!({})),
        ("vulnerability.evaluations.list", json!({})),
        ("vulnerability.evaluations.get", json!({"id":"missing"})),
        ("config.preview", json!({"section":"capture","generation":"missing","changes":{}})),
    ];
    for (index, (tool, args)) in cases.into_iter().enumerate() {
        let mut client = connect(&r);
        hello_as(&mut client, "human:local");
        let response = call(&mut client, (index + 1) as i64, tool, args);
        assert_eq!(response["id"], index + 1, "{tool}: {response}");
        assert!(response.get("result").is_some() || response.get("error").is_some(), "{tool}: {response}");
        assert_ne!(response["error"]["code"], -32001, "authorized read denied: {tool}: {response}");
    }
}

#[test]
fn completed_reliability_reads_can_lose_replies_without_state_changes() {
    let r = start("new-read-lost-replies");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let cases = [
        ("rules.replay", json!({"limit":1})),
        ("content.status", json!({})),
        ("lookups.list", json!({})),
        ("docker.status", json!({})),
        ("file.baseline.status", json!({})),
        ("assessment.status", json!({})),
        ("assessment.jobs.list", json!({})),
        ("assessment.jobs.get", json!({"id":"missing"})),
        ("vulnerability.preview", json!({})),
        ("config_check.preview", json!({})),
        ("config_check.runs.list", json!({})),
        ("vulnerability.evaluations.list", json!({})),
        ("vulnerability.evaluations.get", json!({"id":"missing"})),
        ("config.preview", json!({"section":"capture","generation":"missing","changes":{}})),
    ];
    for (index, (tool, args)) in cases.into_iter().enumerate() {
        let mut client = connect(&r);
        hello_as(&mut client, "human:local");
        let guard = r.store.lock().unwrap();
        send_line(&mut client, &json!({"jsonrpc":"2.0","id":index + 1,
            "method":"tools.call","params":{"tool":tool,"args":args}}));
        drop(client);
        drop(guard);
    }
    std::thread::sleep(Duration::from_millis(100));
    let guard = r.store.lock().unwrap();
    assert_eq!(guard.count().unwrap(), before_events);
    assert_eq!(guard.audit_count().unwrap(), before_audit);
    drop(guard);
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    assert!(call(&mut fresh, 99, "assessment.status", json!({}))["result"].is_object());
}

#[test]
fn disconnected_unterminated_reliability_writes_are_never_admitted() {
    let r = start("new-tools-disconnect-matrix");
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let cases = [
        ("content.import", json!({"trust":"unverified","content":{"schema_version":1,
            "kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z",
            "entries":[{"type":"ip","value":"203.0.113.6"}]}})),
        ("assessment.jobs.start", json!({})),
        ("vulnerability.evaluations.start", json!({})),
        ("config_check.runs.start", json!({})),
        ("lookups.update", json!({"name":"probe","kind":"ip","values":["203.0.113.9"]})),
        ("file.baseline.reconcile", json!({"roots":["/tmp"],"gap_detected":false})),
        ("file.baseline.stop_watching", json!({})),
        ("docker.reconcile", json!({"gap_detected":false})),
        ("docker.stop_watching", json!({})),
    ];
    for (index, (tool, args)) in cases.into_iter().enumerate() {
        let mut client = connect(&r);
        hello_as(&mut client, "human:local");
        client.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
        let request = json!({"jsonrpc":"2.0","id":index + 1,"method":"tools.call",
            "params":{"tool":tool,"args":args}});
        write!(client, "{request}").unwrap(); // intentionally no frame terminator
        client.shutdown(std::net::Shutdown::Write).unwrap();
        assert!(read_line(&client).is_none(), "{tool} must not get a reply or execute");
    }
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    assert_eq!(lookup_revision(&r), 0, "disconnected_unterminated_reliability_writes_are_never_admitted must not save lookups");
    assert!(symbiotd::assessment_jobs::list(
        &r.store.lock().unwrap().module("assessment.jobs")).unwrap().is_empty());
    assert_eq!(symbiotd::content_generations::status(
        &r.store.lock().unwrap().module("content.generations")).unwrap()["available"], false);
    assert_eq!(symbiotd::file_recovery::status(
        &r.store.lock().unwrap().module("file.baseline")).unwrap()["available"], false);
    assert_eq!(symbiotd::docker_recovery::status(
        &r.store.lock().unwrap().module("docker.inventory")).unwrap()["available"], false);
    let mut valid = connect(&r);
    hello_as(&mut valid, "human:local");
    assert!(call(&mut valid, 99, "assessment.status", json!({}))["result"].is_object());
}

#[test]
fn new_tools_require_hello_before_dispatch_without_side_effects() {
    let r = start("new-tools-prehello-matrix");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    // Each request uses a new socket: a failed handshake cannot be inherited
    // from a previous case. Include complete write shapes so authentication,
    // rather than schema validation, is the refusal being exercised.
    let cases = [
        ("rules.replay", json!({"limit": 1})),
        ("content.status", json!({})),
        ("lookups.list", json!({})),
        ("docker.status", json!({})),
        ("file.baseline.status", json!({})),
        ("assessment.status", json!({})),
        ("assessment.jobs.list", json!({})),
        ("assessment.jobs.get", json!({"id":"missing"})),
        ("vulnerability.preview", json!({})),
        ("config_check.preview", json!({})),
        ("config_check.runs.list", json!({})),
        ("vulnerability.evaluations.list", json!({})),
        ("vulnerability.evaluations.get", json!({"id":"missing"})),
        ("config.preview", json!({"section":"capture","generation":"missing","changes":{}})),
        ("content.import", json!({"trust":"unverified","content":{"schema_version":1,
            "kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z",
            "entries":[{"type":"ip","value":"203.0.113.6"}]}})),
        ("assessment.jobs.start", json!({})),
        ("vulnerability.evaluations.start", json!({})),
        ("config_check.runs.start", json!({})),
        ("lookups.update", json!({"name":"probe","kind":"ip","values":["203.0.113.9"]})),
        ("file.baseline.reconcile", json!({"roots":["/tmp"],"gap_detected":false})),
        ("file.baseline.stop_watching", json!({})),
        ("docker.reconcile", json!({"gap_detected":false})),
        ("docker.stop_watching", json!({})),
    ];
    for (index, (tool, args)) in cases.into_iter().enumerate() {
        let mut client = connect(&r);
        let reply = rpc(&mut client, index as i64 + 1, "tools.call",
            json!({"tool":tool,"args":args}));
        assert_eq!(reply["error"]["data"]["code"], "NOT_AUTHENTICATED",
            "{tool} must not reach dispatch before hello: {reply}");
        assert_eq!(reply["error"]["data"]["outcome"], "not_admitted");
        assert_eq!(reply["error"]["data"]["retry"], "never");
    }
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    assert_eq!(lookup_revision(&r), 0, "new_tools_require_hello_before_dispatch_without_side_effects must not save lookups");
    assert!(symbiotd::assessment_jobs::list(
        &r.store.lock().unwrap().module("assessment.jobs")).unwrap().is_empty());
    assert_eq!(symbiotd::content_generations::status(
        &r.store.lock().unwrap().module("content.generations")).unwrap()["available"], false);
    assert_eq!(symbiotd::file_recovery::status(
        &r.store.lock().unwrap().module("file.baseline")).unwrap()["available"], false);
    assert_eq!(symbiotd::docker_recovery::status(
        &r.store.lock().unwrap().module("docker.inventory")).unwrap()["available"], false);
    let mut authenticated = connect(&r);
    assert_eq!(hello_as(&mut authenticated, "human:local")["result"]["role"], "owner");
    assert!(call(&mut authenticated, 99, "assessment.status", json!({}))["result"].is_object());
}

#[test]
fn confirmation_only_plan_is_journaled_when_it_executes_over_socket() {
    let r = start("action-plan-receipts");
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let created = rpc(
        &mut human,
        1,
        "actions.plan",
        json!({"steps":[{"tool":"destinations.set_verdict",
            "args":{"ip":"9.9.9.9","verdict":"watch"}}]}),
    );
    let plan_id = created["result"]["plan"]["id"].as_str().expect("plan ID").to_owned();
    let first = {
        let guard = r.store.lock().unwrap();
        symbiotd::action_reconciliation::list(&guard.module("action.reconciliation")).unwrap()
    };
    assert!(first.is_empty(), "a plan waiting for confirmation has no effect to reconcile");
    let confirmed = rpc(&mut human, 2, "actions.confirm", json!({"plan":plan_id}));
    assert_eq!(confirmed["result"]["ran"][0]["ok"], true, "{confirmed}");
    let receipts = {
        let guard = r.store.lock().unwrap();
        symbiotd::action_reconciliation::list(&guard.module("action.reconciliation")).unwrap()
    };
    assert_eq!(receipts.len(), 1);
    assert_eq!(receipts[0]["plan_id"], plan_id);
    assert!(receipts[0]["step_id"].is_null());
    assert_eq!(receipts[0]["state"], "observed");
}

#[test]
fn step_specific_write_errors_keep_typed_retry_guidance_over_socket() {
    let r = start("typed-step-error");
    r.write
        .lock()
        .unwrap()
        .profiles
        .set_active("read-only", "human:local")
        .unwrap();
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let denied = rpc(
        &mut human,
        1,
        "actions.plan",
        json!({"steps":[{"tool":"destinations.set_verdict","args":{"ip":"203.0.113.1","verdict":"flagged"}}]}),
    );
    assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_PROFILE");
    assert_eq!(denied["error"]["data"]["step"], "s1");
    assert_eq!(denied["error"]["data"]["outcome"], "not_admitted");
    assert_eq!(denied["error"]["data"]["retryable"], false);
    assert_eq!(denied["error"]["data"]["retry"], "never");
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn every_registered_tool_rejects_unknown_arguments_before_dispatch() {
    let r = start("all-tools-malformed-matrix");
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let tools = symbiotd::tools::shipped();
    assert!(!tools.is_empty());
    for (index, descriptor) in tools.iter().enumerate() {
        let name = descriptor["name"].as_str().expect("registered tool name");
        let reply = rpc(
            &mut human,
            index as i64 + 1,
            "tools.call",
            json!({"tool":name,"args":{"__unexpected_probe__":true}}),
        );
        assert_eq!(
            reply["error"]["data"]["code"], "INVALID_ARGS",
            "{name} must reject unknown fields before dispatch: {reply}"
        );
        if descriptor["input_schema"]["required"]
            .as_array()
            .is_some_and(|required| !required.is_empty())
        {
            let missing = rpc(
                &mut human,
                tools.len() as i64 + index as i64 + 1,
                "tools.call",
                json!({"tool":name,"args":{}}),
            );
            assert_eq!(
                missing["error"]["data"]["code"], "INVALID_ARGS",
                "{name} must reject missing required fields before dispatch: {missing}"
            );
        }
    }
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn verified_content_import_uses_configured_key_over_socket_and_preserves_active_on_tamper() {
    use ed25519_dalek::{Signer, SigningKey};
    let r = start("verified-content-import");
    let signer = SigningKey::from_bytes(&[9u8; 32]);
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    r.write.lock().unwrap().content_trust_keys.insert(
        "owner".into(), hex(signer.verifying_key().as_bytes()));
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let status = call(&mut human, 1, "content.status", json!({}));
    assert_eq!(status["result"]["verification_available"], true);
    let mut bundle = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0",
        "generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"203.0.113.11"}]});
    let mut message = b"symbiot-content-v1\0".to_vec();
    message.extend(serde_json::to_vec(&bundle).unwrap());
    bundle["signature"] = json!({"algorithm":"ed25519","key_id":"owner",
        "value":hex(&signer.sign(&message).to_bytes())});
    let imported = call(&mut human, 2, "content.import", json!({"trust":"verified","content":bundle}));
    assert_eq!(imported["result"]["trust"], "verified", "{imported}");
    assert_eq!(imported["result"]["signing_key_id"], "owner");
    let generation = imported["result"]["generation"].clone();
    bundle["entries"][0]["value"] = json!("203.0.113.12");
    let denied = rpc(&mut human, 3, "tools.call", json!({"tool":"content.import",
        "args":{"trust":"verified","content":bundle}}));
    assert_eq!(denied["error"]["data"]["code"], "INVALID_ARGS", "{denied}");
    let after = call(&mut human, 4, "content.status", json!({}));
    assert_eq!(after["result"]["generation"], generation);
    assert_eq!(after["result"]["signing_key_id"], "owner");

    let mut vulnerability = json!({"schema_version":1,"kind":"vulnerability_feed",
        "version":"1.0.0","generated_at":"2026-10-20T00:00:00Z","entries":[]});
    let mut message = b"symbiot-content-v1\0".to_vec();
    message.extend(serde_json::to_vec(&vulnerability).unwrap());
    vulnerability["signature"] = json!({"algorithm":"ed25519","key_id":"owner",
        "value":hex(&signer.sign(&message).to_bytes())});
    let imported_vulnerability = call(&mut human, 5, "content.import",
        json!({"trust":"verified","content":vulnerability}));
    assert_eq!(imported_vulnerability["result"]["trust"], "verified");
    let assessment = call(&mut human, 6, "assessment.status", json!({}));
    assert_eq!(assessment["result"]["vulnerability_content"]["trust"], "verified");
    assert_eq!(assessment["result"]["vulnerability_content"]["consumed"], false);
    assert_eq!(assessment["result"]["checks"][1]["status"], "unknown");
    assert!(assessment["result"]["checks"][1]["reason"].as_str().unwrap().contains("no current completed review"));
    let both = call(&mut human, 7, "content.status", json!({}));
    assert_eq!(both["result"]["generations"]["ioc_feed"]["generation"], generation);
}

#[test]
fn content_import_failure_preserves_active_generation() {
    let r = start("content-import");
    let mut human = connect(&r);
    hello_as(&mut human, "human:ek");
    let valid = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"203.0.113.5"}]});
    let imported = rpc(
        &mut human,
        1,
        "tools.call",
        json!({
            "tool":"content.import","args":{"trust":"unverified","content":valid}
        }),
    );
    assert_eq!(imported["result"]["trust"], "unverified");
    let generation = imported["result"]["generation"].clone();
    let invalid = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.1","generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"invalid"}]});
    let refused = rpc(
        &mut human,
        2,
        "tools.call",
        json!({
            "tool":"content.import","args":{"trust":"unverified","content":invalid}
        }),
    );
    assert_eq!(refused["error"]["data"]["code"], "INVALID_ARGS");
    let status = call(&mut human, 3, "content.status", json!({}));
    assert_eq!(status["result"]["generation"], generation);
    assert_eq!(status["result"]["trust"], "unverified");

    let r2 = start("content-import-operator");
    let mut operator = connect(&r2);
    hello_as(&mut operator, "operator:automation");
    let denied = rpc(
        &mut operator,
        4,
        "tools.call",
        json!({
            "tool":"content.import","args":{"trust":"unverified","content":valid}
        }),
    );
    assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert_eq!(
        symbiotd::content_generations::status(
            &r2.store.lock().unwrap().module("content.generations")
        )
        .unwrap()["available"],
        false
    );
}

#[test]
fn pipeline_loss_is_visible_over_socket_without_double_counting() {
    use symbiotd::normalize::Normalizer;
    use symbiotd::pipeline::pump;
    use symbiotd::queue::{EventQueue, QueueConfig};

    let r = start("pipeline-loss-socket");
    let queue = EventQueue::new(QueueConfig {
        capacity: 10, rate_limit_eps: 100_000, burst: 100_000,
    });
    let normalizer = Normalizer::new("test-agent", "0.1.0", "test-host", 0);
    let mut invalid = json!({
        "@timestamp":"2026-10-20T10:00:00Z",
        "event":{"kind":"event","category":"process","type":"start","action":"exec","outcome":"success","module":"test"},
        "process":{"pid":1,"name":"true","executable":"/bin/true"}
    });
    invalid.as_object_mut().unwrap().remove("@timestamp");
    assert!(queue.emit("process", "start", invalid));
    for index in 0..500 {
        let file = json!({"@timestamp":"2026-10-20T10:00:00Z",
            "event":{"kind":"event","category":"file","type":"access","action":"open","outcome":"success","module":"test"},
            "file":{"path":format!("/tmp/item-{index}")}});
        queue.emit("file", "access", file);
    }
    let priority = json!({"@timestamp":"2026-10-20T10:00:00Z",
        "event":{"kind":"event","category":"process","type":"start","action":"exec","outcome":"success","module":"test"},
        "process":{"pid":999,"name":"true","executable":"/bin/true"}});
    assert!(queue.emit("process", "start", priority));
    let live = Mutex::new(Vec::new());
    let stats = pump(&queue, &normalizer, &r.store, &live,
        Some(&r.health), "2026-10-20T10:00:00Z", None);
    assert_eq!(stats.stored, 9);
    let totals = queue.totals();
    r.health.set_queue_depth(totals.depth as u64);
    r.health.observe_queue_totals(totals.admitted, totals.dropped, totals.dropped_by_category.clone());
    r.health.observe_queue_totals(totals.admitted, totals.dropped, totals.dropped_by_category);

    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let status = rpc(&mut c, 1, "system.status", json!({}));
    let result = &status["result"];
    assert_eq!(result["dropped"], 492);
    assert_eq!(result["pipeline"]["counts"]["queue_admitted"], 11);
    assert_eq!(result["pipeline"]["counts"]["queue_dropped"], 492);
    assert_eq!(result["pipeline"]["queue_dropped_by_category"]["file"], 492);
    assert_eq!(result["pipeline"]["counts"]["queue_drained"], 10);
    assert_eq!(result["pipeline"]["counts"]["rejected"], 1);
    assert_eq!(result["pipeline"]["counts"]["persisted"], 9);
    assert_eq!(result["pipeline"]["counts"]["subscriber_offers"], 0);
    assert_eq!(result["pipeline"]["queue_depth"], 0);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), 9);
}

#[test]
fn saved_configuration_preview_is_human_only_durable_and_non_passing() {
    let r = start("saved-config-preview");
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut denied = connect(&r);
    hello_as(&mut denied, "operator:remote");
    let refusal = call(&mut denied, 1, "config_check.runs.start", json!({}));
    assert_eq!(refusal["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let plan = rpc(&mut human, 19, "actions.plan",
        json!({"steps":[{"tool":"config_check.runs.start","args":{}}]}));
    assert_eq!(plan["error"]["data"]["code"], "INVALID_ARGS");
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    let started = call(&mut human, 2, "config_check.runs.start", json!({}));
    let first = &started["result"]["run"];
    assert_eq!(first["status"], "partial");
    assert_eq!(first["counts_as_pass"], false);
    assert_eq!(first["result"]["checks"].as_array().unwrap().len(), 50);
    let listed = call(&mut human, 3, "config_check.runs.list", json!({}));
    assert_eq!(listed["result"]["runs"].as_array().unwrap().len(), 1);
    assert_eq!(listed["result"]["runs"][0]["id"], first["id"]);
    let status = call(&mut human, 4, "assessment.status", json!({}));
    assert_eq!(status["result"]["checks"][0]["status"], "unknown");
    assert_eq!(status["result"]["configuration_review"]["latest"]["id"], first["id"]);
    assert_eq!(status["result"]["configuration_review"]["counts_as_pass"], false);
    assert!(r.store.lock().unwrap().audit_count().unwrap() > before_audit);
    let after_first = r.store.lock().unwrap().audit_count().unwrap();
    complete_write_then_lose_reply(&r, "config_check.runs.start", json!({}));
    wait_for_durable_state(|| {
        let guard = r.store.lock().unwrap();
        symbiotd::config_check::saved_runs(&guard.module("config_check.runs"))
            .unwrap().len() == 2 && guard.audit_count().unwrap() > after_first
    });
    let mut fresh = connect(&r);
    hello_as(&mut fresh, "human:local");
    let after_loss = call(&mut fresh, 5, "config_check.runs.list", json!({}));
    assert_eq!(after_loss["result"]["runs"].as_array().unwrap().len(), 2);
}

#[test]
fn built_in_config_preview_is_bounded_read_only_and_non_passing_over_socket() {
    let r = start("config-preview");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let first = call(&mut c, 1, "config_check.preview", json!({}));
    let second = call(&mut c, 2, "config_check.preview", json!({}));
    let result = &first["result"];
    assert_eq!(result["policy_id"], "symbiot-linux-preview");
    assert_eq!(result["coverage"], "partial_baseline");
    assert_eq!(result["counts_as_pass"], false);
    assert_eq!(result["checks"].as_array().unwrap().len(), 50);
    assert_eq!(result["minimum_full_baseline_checks"], 30);
    assert!(result["checks"].as_array().unwrap().iter().any(|row| row["id"] == "command-dir-usr-bin"));
    assert!(result["checks"].as_array().unwrap().iter().any(|row| row["id"] == "shared-memory-mount"));
    assert!(result["checks"].as_array().unwrap().iter().any(|row| row["id"] == "apt-security-origin"));
    assert_eq!(result["checks"], second["result"]["checks"]);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    let status = call(&mut c, 3, "assessment.status", json!({}));
    assert_eq!(status["result"]["checks"][0]["id"], "config_check");
    assert_eq!(status["result"]["checks"][0]["status"], "unknown");
}

#[test]
fn effective_config_preview_rejects_clamped_values_and_leaves_agent_unchanged() {
    let r = start("effective-config-preview");
    r.write.lock().unwrap().effective_config = symbiotd::config::snapshot(&symbiotd::config::Config::default());
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let before = call(&mut c, 1, "config.get", json!({"section":"capture"}));
    let generation = before["result"]["generation"].as_str().unwrap();
    let good = call(&mut c, 2, "config.preview",
        json!({"section":"capture","generation":generation,"changes":{"network":{"include_loopback":true}}}));
    assert_eq!(good["result"]["before"]["include_loopback"], false);
    assert_eq!(good["result"]["after"]["include_loopback"], true);
    assert_eq!(good["result"]["after"]["network"]["include_loopback"], true);
    assert_eq!(good["result"]["writes"], false);
    assert_eq!(good["result"]["applies"], false);
    for (id, changes) in [
        (3, json!({"queue_capacity":0})),
        (4, json!({"limits":{"network_eps":99}})),
        (5, json!({"include_loopback":true,"network":{"include_loopback":false}})),
    ] {
        let denied = call(&mut c, id, "config.preview",
            json!({"section":"capture","generation":generation,"changes":changes}));
        assert_eq!(denied["error"]["data"]["code"], "INVALID_ARGS", "{denied}");
    }
    let stale = call(&mut c, 6, "config.preview",
        json!({"section":"capture","generation":"sha256:stale","changes":{}}));
    assert_eq!(stale["error"]["data"]["code"], "INVALID_ARGS");
    let after = call(&mut c, 7, "config.get", json!({"section":"capture"}));
    assert_eq!(after["result"], before["result"]);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn retained_event_replay_is_read_only_and_bounded() {
    let r = start("rules-replay");
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let result = call(&mut c, 1, "rules.replay", json!({"limit":100}));
    assert_eq!(result["result"]["side_effects"], false);
    assert_eq!(result["result"]["correlation_evaluation"], "applied");
    assert_eq!(result["result"]["event_count"], 0);
    assert!(result["result"]["run_id"].as_str().is_some());
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn correlated_replay_over_socket_is_deterministic_and_read_only() {
    let r = start("correlated-rules-replay");
    let yaml = r#"
- id: dns.repeated
  category: dns
  match: { field: dns.question.name, op: exists }
  correlate: { group_by: [process.executable], window: 30s, count_gte: 2 }
  output: { severity: 3, category: intrusion, summary: { what: "Review repeated DNS activity." } }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "socket-correlation.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    r.store.lock().unwrap().insert_batch(&[
        json!({"@timestamp":"2026-10-20T10:00:00Z","event":{"id":"dns-1","sequence":1,"category":"dns"},"dns":{"question":{"name":"a.test"}},"process":{"executable":"curl"}}),
        json!({"@timestamp":"2026-10-20T10:00:01Z","event":{"id":"dns-2","sequence":2,"category":"dns"},"dns":{"question":{"name":"b.test"}},"process":{"executable":"curl"}}),
    ]).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let first = call(&mut c, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut c, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["correlation_evaluation"], "applied");
    assert_eq!(first["result"]["correlation_skipped_event_count"], 0);
    assert_eq!(first["result"]["generated_alert_count"], 1);
    assert_eq!(first["result"]["alerts"][0]["rule_id"], "dns.repeated");
    assert_eq!(first["result"]["side_effects"], false);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn socket_replay_marks_named_lookup_rules_unavailable() {
    let r = start("list-rule-replay");
    let yaml = r#"
- id: list.only
  category: process
  match: { field: destination.ip, op: in_list, value: known_ips }
  output: { severity: 3, category: intrusion }
- id: list.suppressed
  category: process
  match: { field: process.name, op: eq, value: curl }
  suppress:
    - { field: destination.ip, op: in_list, value: allowed_ips }
  output: { severity: 3, category: intrusion }
- id: plain.match
  category: process
  match: { field: process.name, op: eq, value: curl }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "list-replay.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let normalizer = symbiotd::normalize::Normalizer::new("list-agent", "test", "list-host", 0);
    let event = normalizer.normalize(json!({
        "@timestamp":"2026-10-20T13:00:00Z",
        "event":{"kind":"event","category":"process","type":"start","action":"exec","module":"test"},
        "process":{"name":"curl"},"destination":{"ip":"203.0.113.9"}
    }), "2026-10-20T13:00:00Z").unwrap();
    r.store.lock().unwrap().insert_batch(&[event]).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut c = connect(&r);
    hello_as(&mut c, "human:lists");
    let first = call(&mut c, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut c, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["active_rule_count"], 3);
    assert_eq!(first["result"]["evaluated_rule_count"], 1);
    assert_eq!(first["result"]["list_rule_count"], 2);
    assert_eq!(first["result"]["list_evaluation"], "unavailable");
    assert_eq!(first["result"]["generated_alert_count"], 1);
    assert_eq!(first["result"]["alerts"][0]["rule_id"], "plain.match");
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
    let bad = call(&mut c, 3, "lookups.update", json!({"name":"known_ips","kind":"ip","values":["not-an-ip"]}));
    assert_eq!(bad["error"]["data"]["code"], "INVALID_ARGS");
    let malformed = call(&mut c, 30, "lookups.update", json!({"name":"known_ips","kind":"ip","values":["203.0.113.9",7]}));
    assert_eq!(malformed["error"]["data"]["code"], "INVALID_ARGS");
    let known = call(&mut c, 4, "lookups.update", json!({"name":"known_ips","kind":"ip","values":["203.0.113.9"]}));
    assert_eq!(known["result"]["revision"], 1);
    let partial = call(&mut c, 5, "rules.replay", json!({"limit":100}));
    assert_eq!(partial["result"]["list_evaluation"], "partial");
    assert_eq!(partial["result"]["evaluated_rule_count"], 2);
    assert_eq!(partial["result"]["generated_alert_count"], 2);
    let empty_allow = call(&mut c, 6, "lookups.update", json!({"name":"allowed_ips","kind":"ip","values":[]}));
    assert_eq!(empty_allow["result"]["revision"], 2);
    let applied = call(&mut c, 7, "rules.replay", json!({"limit":100}));
    assert_eq!(applied["result"]["list_evaluation"], "applied");
    assert_eq!(applied["result"]["evaluated_rule_count"], 3);
    assert_eq!(applied["result"]["generated_alert_count"], 3);
    let allowed = call(&mut c, 8, "lookups.update", json!({"name":"allowed_ips","kind":"ip","values":["203.0.113.9"]}));
    assert_eq!(allowed["result"]["revision"], 3);
    let lists = call(&mut c, 9, "lookups.list", json!({}));
    assert_eq!(lists["result"]["available"], true);
    assert_eq!(lists["result"]["lists"].as_array().unwrap().len(), 2);
    assert_eq!(lists["result"]["revisions"], json!([0,1,2,3]));
    let audit_after_updates = r.store.lock().unwrap().audit_count().unwrap();
    assert_eq!(audit_after_updates, before_audit + 3);
    let suppressed = call(&mut c, 10, "rules.replay", json!({"limit":100}));
    assert_eq!(suppressed["result"]["generated_alert_count"], 2);
    assert_ne!(suppressed["result"]["run_id"], applied["result"]["run_id"]);
    let prior = call(&mut c, 31, "rules.replay", json!({"limit":100,"list_revision":1}));
    assert_eq!(prior["result"]["run_id"], partial["result"]["run_id"]);
    assert_eq!(prior["result"]["generated_alert_count"], 2);
    assert_eq!(prior["result"]["list_revision"], 1);
    let missing = call(&mut c, 32, "rules.replay", json!({"list_revision":999}));
    assert_eq!(missing["error"]["data"]["code"], "INVALID_ARGS");
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), audit_after_updates);
    let key = store::load_or_create_key(&r.dir.join("key")).unwrap();
    let reopened = EventStore::open(&r.dir.join("events.db"), &key).unwrap();
    let restored = symbiotd::lookup_catalog::Catalog::load(&reopened.module("lookups")).unwrap();
    assert_eq!(restored.revision, 3);
    assert!(restored.service().contains("allowed_ips", "203.0.113.9"));
}

#[test]
fn raw_dns_wire_decoder_replays_the_same_alerts_as_live_detection() {
    let r = start("raw-dns-replay");
    let wire_query = |label: &[u8; 3]| {
        let mut packet = vec![0x12,0x34,0x01,0x00,0x00,0x01,0x00,0x00,0x00,0x00,0x00,0x00];
        packet.extend_from_slice(&[3]);
        packet.extend_from_slice(label);
        packet.extend_from_slice(&[4,b't',b'e',b's',b't',0,0,1,0,1]);
        packet
    };
    let bad_wire = wire_query(b"bad");
    let good_wire = wire_query(b"oky");
    let mut response_wire = bad_wire.clone();
    response_wire[2] = 0x81;
    response_wire[3] = 0x80;
    response_wire[7] = 1;
    response_wire.extend_from_slice(&[
        0xc0,0x0c, 0,1, 0,1, 0,0,0,60, 0,4, 203,0,113,9
    ]);
    assert!(symbiotd::dnsevent::parse(&bad_wire[..8]).is_err());
    let bad = symbiotd::dnsevent::parse(&bad_wire).unwrap();
    let good = symbiotd::dnsevent::parse(&good_wire).unwrap();
    let response = symbiotd::dnsevent::parse(&response_wire).unwrap();
    assert_eq!(bad.question.name, "bad.test");
    assert_eq!(response.resolved[0].to_string(), "203.0.113.9");
    let yaml = r#"
- id: dns.raw.query
  category: dns
  match:
    all:
      - { field: event.action, op: eq, value: query }
      - { field: dns.question.name, op: eq, value: bad.test }
  output: { severity: 3, category: intrusion }
- id: dns.raw.response
  category: dns
  match:
    all:
      - { field: event.action, op: eq, value: response }
      - { field: dns.response_code, op: eq, value: NOERROR }
      - { field: dns.resolved_ip, op: exists }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "raw-dns.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let normalizer = symbiotd::normalize::Normalizer::new("dns-wire-agent", "test", "dns-host", 0);
    let raw = [
        symbiotd::dnsevent::query_event(&bad, 314, "curl", "flow-1", false, "2026-10-20T12:00:00Z"),
        symbiotd::dnsevent::query_event(&good, 314, "curl", "flow-2", false, "2026-10-20T12:00:01Z"),
        symbiotd::dnsevent::response_event(&response, 314, "curl", "flow-1", "2026-10-20T12:00:02Z"),
    ];
    let events: Vec<_> = raw.into_iter().map(|e| normalizer.normalize(e, "2026-10-20T12:00:03Z").unwrap()).collect();
    assert_eq!(events[2]["dns"]["response_code"], "NOERROR");
    assert_eq!(events[2]["dns"]["resolved_ip"][0], "203.0.113.9");
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let mut live_ids = Vec::new();
    for event in &events {
        for alert in symbiotd::alert::detect_at(
            &mut live, &rules, &lists, std::slice::from_ref(event), "dns-wire-agent",
            event["@timestamp"].as_str().unwrap(), None,
        ) {
            live_ids.push(alert["detector"]["id"].as_str().unwrap().to_owned());
        }
    }
    live_ids.sort();
    assert_eq!(live_ids, ["dns.raw.query", "dns.raw.response"]);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:dns-wire");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], 3);
    assert_eq!(first["result"]["generated_alert_count"], 2);
    assert_eq!(first["result"]["side_effects"], false);
    let mut replay_ids: Vec<String> = first["result"]["alerts"].as_array().unwrap().iter()
        .map(|a| a["rule_id"].as_str().unwrap().to_owned()).collect();
    replay_ids.sort();
    assert_eq!(replay_ids, live_ids);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn raw_proc_net_tcp_row_replays_the_same_alert_as_live_detection() {
    let r = start("raw-proc-net-replay");
    let proc_root = r.dir.join("proc-fixture");
    std::fs::create_dir_all(proc_root.join("net")).unwrap();
    let header = "sl local_address rem_address st tx_queue rx_queue tr tm_when retrnsmt uid timeout inode ref pointer drops\n";
    let row = "0: 010200C0:C350 087100CB:01BB 01 00000000:00000000 00:00000000 00000000 1000 0 4242 1 0 0\n";
    std::fs::write(proc_root.join("net/tcp"), format!("{header}{row}bad row\n")).unwrap();
    let mut source = symbiotd::netsource::NetSource::new(&proc_root, false);
    let raw_start = source.poll("2026-10-20T11:00:00Z");
    assert_eq!(raw_start.len(), 1);
    assert_eq!(raw_start[0]["destination"]["ip"], "203.0.113.8");
    assert_eq!(raw_start[0]["symbiot"]["capture_method"], "proc_poll");
    std::fs::write(proc_root.join("net/tcp"), header).unwrap();
    let raw_end = source.poll("2026-10-20T11:00:01Z");
    assert_eq!(raw_end.len(), 1);
    assert_eq!(raw_end[0]["event"]["type"], "end");
    let normalizer = symbiotd::normalize::Normalizer::new("raw-net-agent", "test", "raw-net-host", 0);
    let events: Vec<_> = raw_start.into_iter().chain(raw_end).map(|event|
        normalizer.normalize(event, "2026-10-20T11:00:02Z").unwrap()).collect();
    let yaml = r#"
- id: network.raw.destination
  category: network
  match:
    all:
      - { field: event.type, op: eq, value: connection }
      - { field: destination.ip, op: eq, value: "203.0.113.8" }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "raw-network.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let live_ids: Vec<_> = events.iter().flat_map(|event| symbiotd::alert::detect_at(
        &mut live, &rules, &lists, std::slice::from_ref(event), "raw-net-agent",
        event["@timestamp"].as_str().unwrap(), None,
    )).map(|alert| alert["detector"]["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(live_ids, ["network.raw.destination"]);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:raw-network");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], 2);
    assert_eq!(first["result"]["generated_alert_count"], 1);
    assert_eq!(first["result"]["alerts"][0]["rule_id"], live_ids[0]);
    assert_eq!(first["result"]["side_effects"], false);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn raw_proc_process_record_replays_the_same_alert_as_live_detection() {
    let r = start("raw-proc-process-replay");
    let proc_root = r.dir.join("process-fixture");
    std::fs::create_dir_all(&proc_root).unwrap();
    let mut source = symbiotd::capture::ProcessCapture::with_root(&proc_root);
    source.prime();
    let pid_dir = proc_root.join("314");
    std::fs::create_dir(&pid_dir).unwrap();
    std::fs::write(pid_dir.join("stat"), "314 (curl) S 1 0 0 0\n").unwrap();
    std::fs::write(pid_dir.join("cmdline"), b"curl\0https://example.test\0").unwrap();
    std::fs::write(pid_dir.join("status"), "Name:\tcurl\nUid:\t1000 1000 1000 1000\n").unwrap();
    std::os::unix::fs::symlink("/usr/bin/curl", pid_dir.join("exe")).unwrap();
    let raw_start = source.poll("2026-10-20T11:10:00Z");
    assert_eq!(raw_start.len(), 1);
    assert_eq!(raw_start[0]["process"]["executable"], "/usr/bin/curl");
    assert_eq!(raw_start[0]["user"]["id"], 1000);
    std::fs::remove_dir_all(&pid_dir).unwrap();
    let raw_end = source.poll("2026-10-20T11:10:01Z");
    assert_eq!(raw_end.len(), 1);
    assert_eq!(raw_end[0]["event"]["type"], "end");
    let normalizer = symbiotd::normalize::Normalizer::new("raw-proc-agent", "test", "raw-proc-host", 0);
    let events: Vec<_> = raw_start.into_iter().chain(raw_end).map(|event|
        normalizer.normalize(event, "2026-10-20T11:10:02Z").unwrap()).collect();
    let yaml = r#"
- id: process.raw.exec
  category: process
  match:
    all:
      - { field: event.type, op: eq, value: start }
      - { field: process.executable, op: eq, value: /usr/bin/curl }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "raw-process.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let live_ids: Vec<_> = events.iter().flat_map(|event| symbiotd::alert::detect_at(
        &mut live, &rules, &lists, std::slice::from_ref(event), "raw-proc-agent",
        event["@timestamp"].as_str().unwrap(), None,
    )).map(|alert| alert["detector"]["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(live_ids, ["process.raw.exec"]);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:raw-process");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], 2);
    assert_eq!(first["result"]["generated_alert_count"], 1);
    assert_eq!(first["result"]["alerts"][0]["rule_id"], live_ids[0]);
    assert_eq!(first["result"]["side_effects"], false);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[cfg(feature = "ebpf")]
#[test]
fn raw_ebpf_tcp_record_replays_the_same_alert_as_live_detection() {
    use symbiotd_common::network::{TcpEvent, TCP_CONNECT, TCP_END};
    let r = start("raw-ebpf-tcp-replay");
    let mut record = TcpEvent {
        kind: TCP_CONNECT, pid: 4_000_000, uid: 1000, family: 2,
        sport: 50_000, dport: 443, direction: 1, start_ticks: 12_345,
        ..Default::default()
    };
    record.saddr[..4].copy_from_slice(&[192, 0, 2, 1]);
    record.daddr[..4].copy_from_slice(&[203, 0, 113, 8]);
    record.comm[..4].copy_from_slice(b"curl");
    let start = symbiotd::tcp_capture::convert(&record, "2026-10-20T11:20:00Z", false).unwrap();
    assert_eq!(start["symbiot"]["capture_method"], "ebpf_tcp");
    assert_eq!(start["destination"]["ip"], "203.0.113.8");
    record.kind = TCP_END;
    record.bytes_out = 123;
    record.bytes_in = 456;
    record.duration_ns = 123_456_789;
    let end = symbiotd::tcp_capture::convert(&record, "2026-10-20T11:20:01Z", false).unwrap();
    assert_eq!(end["network"]["bytes"], 579);
    let normalizer = symbiotd::normalize::Normalizer::new("raw-tcp-agent", "test", "raw-tcp-host", 0);
    let events: Vec<_> = [start, end].into_iter().map(|event|
        normalizer.normalize(event, "2026-10-20T11:20:02Z").unwrap()).collect();
    let yaml = r#"
- id: network.raw.ebpf.destination
  category: network
  match:
    all:
      - { field: event.type, op: eq, value: connection }
      - { field: destination.ip, op: eq, value: "203.0.113.8" }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "raw-ebpf-tcp.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let live_ids: Vec<_> = events.iter().flat_map(|event| symbiotd::alert::detect_at(
        &mut live, &rules, &lists, std::slice::from_ref(event), "raw-tcp-agent",
        event["@timestamp"].as_str().unwrap(), None,
    )).map(|alert| alert["detector"]["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(live_ids, ["network.raw.ebpf.destination"]);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:raw-ebpf-tcp");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], 2);
    assert_eq!(first["result"]["generated_alert_count"], 1);
    assert_eq!(first["result"]["alerts"][0]["rule_id"], live_ids[0]);
    assert_eq!(first["result"]["side_effects"], false);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[cfg(feature = "ebpf")]
#[test]
fn raw_ebpf_process_record_replays_the_same_alert_as_live_detection() {
    use symbiotd_common::{ProcEvent, ARG_SLOT, ARG_SLOTS, COMM_LEN, EV_END, EV_START, EXE_LEN};
    let r = start("raw-ebpf-process-replay");
    let mut record = ProcEvent {
        kind: EV_START, pid: 314, ppid: 1, uid: 1000, ts_ns: 123_456,
        cgroup_id: 0, exit_code: 0, signal: 0, args_len: 1, args_truncated: 0,
        comm: [0; COMM_LEN], exe: [0; EXE_LEN], args: [[0; ARG_SLOT]; ARG_SLOTS],
    };
    record.comm[..4].copy_from_slice(b"curl");
    record.exe[..13].copy_from_slice(b"/usr/bin/curl");
    record.args[0][..4].copy_from_slice(b"curl");
    let mut lineage = std::collections::HashMap::new();
    let start = symbiotd::ebpf_capture::convert(&record, "2026-10-20T11:30:00Z", &mut lineage);
    assert_eq!(start["event"]["module"], "capture.ebpf_process");
    assert_eq!(start["process"]["executable"], "/usr/bin/curl");
    assert_eq!(start["process"]["args"][0], "curl");
    record.kind = EV_END;
    record.exit_code = 7;
    let end = symbiotd::ebpf_capture::convert(&record, "2026-10-20T11:30:01Z", &mut lineage);
    assert_eq!(end["event"]["outcome"], "failure");
    assert_eq!(end["process"]["exit_code"], 7);
    let normalizer = symbiotd::normalize::Normalizer::new("raw-ebpf-agent", "test", "raw-ebpf-host", 0);
    let events: Vec<_> = [start, end].into_iter().map(|event|
        normalizer.normalize(event, "2026-10-20T11:30:02Z").unwrap()).collect();
    let yaml = r#"
- id: process.raw.ebpf.exec
  category: process
  match:
    all:
      - { field: event.type, op: eq, value: start }
      - { field: process.executable, op: eq, value: /usr/bin/curl }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "raw-ebpf-process.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let live_ids: Vec<_> = events.iter().flat_map(|event| symbiotd::alert::detect_at(
        &mut live, &rules, &lists, std::slice::from_ref(event), "raw-ebpf-agent",
        event["@timestamp"].as_str().unwrap(), None,
    )).map(|alert| alert["detector"]["id"].as_str().unwrap().to_owned()).collect();
    assert_eq!(live_ids, ["process.raw.ebpf.exec"]);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:raw-ebpf-process");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], 2);
    assert_eq!(first["result"]["generated_alert_count"], 1);
    assert_eq!(first["result"]["alerts"][0]["rule_id"], live_ids[0]);
    assert_eq!(first["result"]["side_effects"], false);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn normalized_event_categories_replay_the_same_rules_as_live_detection() {
    let r = start("normalized-replay-matrix");
    let yaml = r#"
- id: process.curl
  category: process
  match: { field: process.name, op: eq, value: curl }
  output: { severity: 3, category: intrusion }
- id: network.destination
  category: network
  match: { field: destination.ip, op: eq, value: "203.0.113.8" }
  output: { severity: 3, category: intrusion }
- id: dns.question
  category: dns
  match: { field: dns.question.name, op: eq, value: "bad.test" }
  output: { severity: 3, category: intrusion }
- id: file.change
  category: file
  match: { field: file.path, op: eq, value: "/tmp/replay-config" }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = symbiotd::rules::parse_rules(yaml, "matrix.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let normalizer = symbiotd::normalize::Normalizer::new("matrix-agent", "test", "matrix-host", 0);
    let raw = [
        ("process", "start", json!({"process":{"name":"curl"}})),
        ("network", "connection", json!({"destination":{"ip":"203.0.113.8"}})),
        ("dns", "protocol", json!({"dns":{"question":{"name":"bad.test"}}})),
        ("file", "change", json!({"file":{"path":"/tmp/replay-config"}})),
        ("network", "connection", json!({"destination":{"ip":"192.0.2.50"}})),
    ];
    let mut events = Vec::new();
    for (n, (category, kind, fields)) in raw.into_iter().enumerate() {
        let mut event = json!({
            "@timestamp":format!("2026-10-20T10:00:{n:02}Z"),
            "event":{"kind":"event","category":category,"type":kind,"action":"observed","module":"test"}
        });
        for (key, value) in fields.as_object().unwrap() {
            event[key] = value.clone();
        }
        events.push(normalizer.normalize(event, "2026-10-20T10:00:00Z").unwrap());
    }
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let mut live_rules = Vec::new();
    for event in &events {
        for alert in symbiotd::alert::detect_at(
            &mut live, &rules, &lists, std::slice::from_ref(event), "matrix-agent",
            event["@timestamp"].as_str().unwrap(), None,
        ) {
            live_rules.push(alert["detector"]["id"].as_str().unwrap().to_owned());
        }
    }
    live_rules.sort();
    assert_eq!(live_rules, ["dns.question", "file.change", "network.destination", "process.curl"]);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut c = connect(&r);
    hello_as(&mut c, "human:ek");
    let first = call(&mut c, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut c, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], 5);
    assert_eq!(first["result"]["correlation_evaluation"], "applied");
    assert_eq!(first["result"]["generated_alert_count"], 4);
    let mut replay_rules: Vec<String> = first["result"]["alerts"].as_array().unwrap()
        .iter().map(|row| row["rule_id"].as_str().unwrap().to_owned()).collect();
    replay_rules.sort();
    assert_eq!(replay_rules, live_rules);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn every_normalized_category_type_replays_the_same_rule_as_live_detection() {
    let r = start("all-normalized-types-replay");
    let categories = [
        "process", "network", "dns", "file", "syscall", "device", "authentication",
        "iam", "package", "configuration", "vulnerability", "secret", "malware",
        "host", "container", "log", "web", "ml", "action", "ai", "agent", "cloud",
    ];
    let mut yaml = String::new();
    let mut cases = Vec::new();
    for category in categories {
        let types = symbiotd::normalize::allowed_types(category).unwrap();
        assert!(!types.is_empty());
        for etype in types {
            let id = format!("matrix.{category}.{etype}");
            yaml.push_str(&format!("- id: {id}\n  category: {category}\n  match: {{ field: event.type, op: eq, value: {etype} }}\n  output: {{ severity: 3, category: intrusion }}\n"));
            cases.push((category, *etype, id));
        }
    }
    assert_eq!(cases.len(), 61, "review the matrix when normalized types change");
    assert!(cases.len() <= symbiotd::replay::MAX_EVENTS as usize);
    assert!(cases.len() <= symbiotd::replay::MAX_RULES);
    let (parsed, disabled) = symbiotd::rules::parse_rules(&yaml, "all-types.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let normalizer = symbiotd::normalize::Normalizer::new("all-types-agent", "test", "matrix-host", 0);
    let mut events = Vec::new();
    for (index, (category, etype, _)) in cases.iter().enumerate() {
        let event = json!({
            "@timestamp":format!("2026-10-20T10:{:02}:{:02}Z", index / 60, index % 60),
            "event":{"kind":"event","category":category,"type":etype,"action":"matrix","module":"test"}
        });
        events.push(normalizer.normalize(event, "2026-10-20T10:00:00Z").unwrap());
    }
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let mut live_ids = Vec::new();
    for event in &events {
        for alert in symbiotd::alert::detect_at(
            &mut live, &rules, &lists, std::slice::from_ref(event), "all-types-agent",
            event["@timestamp"].as_str().unwrap(), None,
        ) {
            live_ids.push(alert["detector"]["id"].as_str().unwrap().to_owned());
        }
    }
    live_ids.sort();
    let mut expected: Vec<String> = cases.iter().map(|(_, _, id)| id.clone()).collect();
    expected.sort();
    assert_eq!(live_ids, expected);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:matrix");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], cases.len());
    assert_eq!(first["result"]["generated_alert_count"], cases.len());
    assert_eq!(first["result"]["side_effects"], false);
    let mut replay_ids: Vec<String> = first["result"]["alerts"].as_array().unwrap().iter()
        .map(|alert| alert["rule_id"].as_str().unwrap().to_owned()).collect();
    replay_ids.sort();
    assert_eq!(replay_ids, live_ids);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn normalized_source_fields_and_operators_replay_like_live_detection() {
    let r = start("field-operator-replay");
    let cases: Vec<(&str, &str, &str, &str, serde_json::Value, serde_json::Value, Option<serde_json::Value>)> = vec![
        ("process", "start", "process.name", "eq", json!({"process":{"name":"curl"}}), json!({"process":{"name":"wget"}}), Some(json!("curl"))),
        ("process", "start", "process.name", "ne", json!({"process":{"name":"curl"}}), json!({"process":{"name":"wget"}}), Some(json!("wget"))),
        ("process", "start", "process.name", "in", json!({"process":{"name":"curl"}}), json!({"process":{"name":"wget"}}), Some(json!(["curl","bash"]))),
        ("process", "start", "process.name", "not_in", json!({"process":{"name":"curl"}}), json!({"process":{"name":"wget"}}), Some(json!(["wget"]))),
        ("process", "start", "process.executable", "contains", json!({"process":{"executable":"/usr/bin/curl"}}), json!({"process":{"executable":"/usr/bin/wget"}}), Some(json!("curl"))),
        ("file", "change", "file.path", "starts_with", json!({"file":{"path":"/tmp/a"}}), json!({"file":{"path":"/var/tmp/a"}}), Some(json!("/tmp/"))),
        ("file", "change", "file.path", "ends_with", json!({"file":{"path":"/tmp/a.conf"}}), json!({"file":{"path":"/tmp/a.log"}}), Some(json!(".conf"))),
        ("dns", "protocol", "dns.question.name", "regex", json!({"dns":{"question":{"name":"bad.test"}}}), json!({"dns":{"question":{"name":"good.test"}}}), Some(json!("^bad\\."))),
        ("network", "connection", "network.bytes", "gt", json!({"network":{"bytes":42}}), json!({"network":{"bytes":10}}), Some(json!(20))),
        ("network", "connection", "network.bytes", "gte", json!({"network":{"bytes":20}}), json!({"network":{"bytes":19}}), Some(json!(20))),
        ("network", "connection", "network.bytes", "lt", json!({"network":{"bytes":10}}), json!({"network":{"bytes":30}}), Some(json!(20))),
        ("network", "connection", "network.bytes", "lte", json!({"network":{"bytes":20}}), json!({"network":{"bytes":21}}), Some(json!(20))),
        ("network", "connection", "destination.ip", "cidr", json!({"destination":{"ip":"203.0.113.8"}}), json!({"destination":{"ip":"192.0.2.8"}}), Some(json!("203.0.113.0/24"))),
        ("dns", "protocol", "dns.question.name", "exists", json!({"dns":{"question":{"name":"exists.test"}}}), json!({"dns":{}}), None),
        ("file", "change", "file.path", "missing", json!({"file":{}}), json!({"file":{"path":"/tmp/existing"}}), None),
    ];
    assert_eq!(cases.len(), 15);
    let mut rules_json = Vec::new();
    let normalizer = symbiotd::normalize::Normalizer::new("operator-agent", "test", "operator-host", 0);
    let mut events = Vec::new();
    let mut expected = Vec::new();
    for (n, (category, kind, field, op, positive, negative, want)) in cases.iter().enumerate() {
        let id = format!("operator.{op}");
        let marker = format!("operator-{op}");
        let mut condition = json!({"field":field,"op":op});
        if let Some(value) = want { condition["value"] = value.clone(); }
        rules_json.push(json!({
            "id":id,"category":category,
            "match":{"all":[{"field":"event.action","op":"eq","value":marker},condition]},
            "output":{"severity":3,"category":"intrusion"}
        }));
        expected.push(id);
        for (offset, payload) in [positive, negative].into_iter().enumerate() {
            let mut event = json!({
                "@timestamp":format!("2026-10-20T11:00:{:02}Z", n * 2 + offset),
                "event":{"kind":"event","category":category,"type":kind,"action":marker,"module":"test"}
            });
            for (key, value) in payload.as_object().unwrap() { event[key] = value.clone(); }
            events.push(normalizer.normalize(event, "2026-10-20T11:00:00Z").unwrap());
        }
    }
    let yaml = serde_json::to_string(&rules_json).unwrap();
    let (parsed, disabled) = symbiotd::rules::parse_rules(&yaml, "operators.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let rules = symbiotd::rules::RuleSet::new(parsed.clone(), disabled.clone());
    r.write.lock().unwrap().rules = symbiotd::rules::RuleSet::new(parsed, disabled);
    let mut live = symbiotd::alert::Alerts::default();
    let lists = std::collections::HashMap::new();
    let mut live_ids = Vec::new();
    for event in &events {
        for alert in symbiotd::alert::detect_at(
            &mut live, &rules, &lists, std::slice::from_ref(event), "operator-agent",
            event["@timestamp"].as_str().unwrap(), None,
        ) {
            live_ids.push(alert["detector"]["id"].as_str().unwrap().to_owned());
        }
    }
    live_ids.sort();
    expected.sort();
    assert_eq!(live_ids, expected);
    r.store.lock().unwrap().insert_batch(&events).unwrap();
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_audit = r.store.lock().unwrap().audit_count().unwrap();
    let mut client = connect(&r);
    hello_as(&mut client, "human:operator");
    let first = call(&mut client, 1, "rules.replay", json!({"limit":100}));
    let second = call(&mut client, 2, "rules.replay", json!({"limit":100}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(first["result"]["event_count"], events.len());
    assert_eq!(first["result"]["generated_alert_count"], cases.len());
    assert_eq!(first["result"]["side_effects"], false);
    let mut replay_ids: Vec<String> = first["result"]["alerts"].as_array().unwrap().iter()
        .map(|alert| alert["rule_id"].as_str().unwrap().to_owned()).collect();
    replay_ids.sort();
    assert_eq!(replay_ids, live_ids);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(r.store.lock().unwrap().audit_count().unwrap(), before_audit);
}

#[test]
fn rules_replay_includes_active_unverified_ioc_preview_without_alert_side_effects() {
    let r = start("ioc-preview");
    r.store.lock().unwrap().insert_batch(&[
        json!({"@timestamp":"2026-10-20T10:00:00Z","event":{"id":"ioc-event-1","sequence":1,"category":"network"},"destination":{"ip":"203.0.113.5"}}),
    ]).unwrap();
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let feed = json!({"schema_version":1,"kind":"ioc_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z","entries":[{"type":"ip","value":"203.0.113.5"}]});
    let imported = rpc(
        &mut human,
        1,
        "tools.call",
        json!({"tool":"content.import","args":{"trust":"unverified","content":feed}}),
    );
    assert_eq!(imported["result"]["trust"], "unverified");
    let ioc_generation = imported["result"]["generation"].clone();
    let vulnerability_feed = json!({"schema_version":1,"kind":"vulnerability_feed",
        "version":"1.0.0","generated_at":"2026-10-20T00:00:00Z",
        "entries":[{"package":"demo","ecosystem":"cargo","version_range":"<1.2.0",
            "advisory":"GHSA-demo","severity":"high"}]});
    let vulnerability = rpc(&mut human, 2, "tools.call",
        json!({"tool":"content.import","args":{"trust":"unverified","content":vulnerability_feed}}));
    let vulnerability_generation = vulnerability["result"]["generation"].clone();
    let content_status = call(&mut human, 3, "content.status", json!({}));
    assert_eq!(content_status["result"]["generations"]["ioc_feed"]["generation"], ioc_generation);
    assert_eq!(content_status["result"]["generations"]["vulnerability_feed"]["generation"], vulnerability_generation);
    let assessment = call(&mut human, 4, "assessment.status", json!({}));
    assert_eq!(assessment["result"]["vulnerability_content"]["generation"], vulnerability_generation);
    assert_eq!(assessment["result"]["vulnerability_content"]["consumed"], false);
    assert_eq!(assessment["result"]["checks"][1]["status"], "unknown");
    let before_events = r.store.lock().unwrap().count().unwrap();
    let before_alerts = r
        .store
        .lock()
        .unwrap()
        .module("alerts")
        .keys()
        .unwrap()
        .len();
    let result = call(&mut human, 5, "rules.replay", json!({"limit":100}));
    assert_eq!(result["result"]["content_matches"]["trust"], "unverified");
    assert_eq!(result["result"]["content_matches"]["match_count"], 1);
    assert_eq!(
        result["result"]["content_matches"]["matched_event_count"],
        1
    );
    assert_eq!(result["result"]["content_matches"]["side_effects"], false);
    assert_eq!(result["result"]["generated_alert_count"], 0);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), before_events);
    assert_eq!(
        r.store
            .lock()
            .unwrap()
            .module("alerts")
            .keys()
            .unwrap()
            .len(),
        before_alerts
    );
}

#[test]
fn interrupted_inventory_source_is_failed_and_never_passes_over_socket() {
    let r = start("assessment-interrupted-source");
    let items: Vec<_> = (0..75).map(|pid| json!({"pid":pid})).collect();
    let id = {
        let guard = r.store.lock().unwrap();
        let module = guard.module("assessment.jobs");
        let job = symbiotd::assessment_jobs::start(
            &module, "2026-10-20T10:00:00Z", &items, true, "2026-10-20T10:00:00Z"
        ).unwrap();
        let id = job["id"].as_str().unwrap().to_owned();
        assert_eq!(symbiotd::assessment_jobs::advance(&module, &id, "2026-10-20T10:00:01Z").unwrap()["processed"], 50);
        module.delete(&format!("source:{id}")).unwrap();
        id
    };
    let mut c = connect(&r);
    hello_as(&mut c, "human:local");
    let job = call(&mut c, 1, "assessment.jobs.get", json!({"id":id}));
    assert_eq!(job["result"]["job"]["state"], "failed");
    assert_eq!(job["result"]["job"]["processed"], 50);
    assert_eq!(job["result"]["job"]["failure"]["code"], "SOURCE_UNAVAILABLE");
    let status = call(&mut c, 2, "assessment.status", json!({}));
    assert_eq!(status["result"]["status"], "unknown");
    assert_eq!(status["result"]["inventory"]["freshness"], "incomplete");
    assert_eq!(status["result"]["inventory"]["job"]["state"], "failed");
    assert_eq!(status["result"]["inventory"]["counts_as_pass"], false);
    assert!(status["result"]["checks"].as_array().unwrap().iter().all(|check| check["status"] == "unknown"));
}

#[test]
fn assessment_status_marks_old_complete_sources_stale_without_a_passing_check() {
    let r = start("assessment-stale-sources");
    let old = (chrono::Utc::now() - chrono::Duration::days(32))
        .format("%Y-%m-%dT%H:%M:%SZ").to_string();
    r.store.lock().unwrap().module("assessment.jobs").put("job:old-complete",
        &json!({"id":"old-complete","kind":"process_inventory","state":"completed",
            "source_completeness":"complete","result_completeness":"complete",
            "observed_at":old,"processed":10,"total":10,"assessment":"inventory_only"})).unwrap();
    r.store.lock().unwrap().module("assessment.jobs").put("source:old-complete",
        &json!((0..10).map(|pid| json!({"pid":pid})).collect::<Vec<_>>())).unwrap();
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0",
        "generated_at":old,"entries":[]});
    let imported = call(&mut human, 1, "content.import",
        json!({"trust":"unverified","content":feed}));
    assert_eq!(imported["result"]["trust"], "unverified");
    let status = call(&mut human, 2, "assessment.status", json!({}));
    assert_eq!(status["result"]["inventory"]["freshness"], "stale");
    assert_eq!(status["result"]["inventory"]["source_age"]["state"], "stale");
    assert_eq!(status["result"]["vulnerability_content"]["freshness"]["state"], "stale");
    assert_eq!(status["result"]["inventory"]["counts_as_pass"], false);
    assert!(status["result"]["checks"].as_array().unwrap().iter()
        .all(|check| check["status"] == "unknown"));
}

#[test]
fn assessment_status_over_socket_never_counts_unknown_as_pass() {
    let r = start("assessment-unknown-status");
    let observed_at = symbiotd::normalize::now_rfc3339();
    r.store.lock().unwrap().module("assessment.jobs").put(
        "job:interrupted-incomplete",
        &json!({"id":"interrupted-incomplete","kind":"process_inventory","state":"running","source_completeness":"incomplete","observed_at":observed_at.clone(),"processed":40,"total":100,"assessment":"inventory_only"}),
    ).unwrap();
    let mut c = connect(&r);
    hello_as(&mut c, "human:local");
    let feed = json!({"schema_version":1,"kind":"vulnerability_feed","version":"1.0.0","generated_at":"2026-10-20T00:00:00Z","entries":[{"package":"demo","ecosystem":"cargo","version_range":"<1.2.0","advisory":"GHSA-demo","severity":"high"}]});
    let imported = rpc(
        &mut c,
        1,
        "tools.call",
        json!({"tool":"content.import","args":{"trust":"unverified","content":feed}}),
    );
    assert_eq!(imported["result"]["trust"], "unverified");
    let reply = rpc(
        &mut c,
        2,
        "tools.call",
        json!({"tool":"assessment.status","args":{}}),
    );
    assert_eq!(reply["result"]["status"], "unknown");
    assert_eq!(reply["result"]["available"], false);
    assert_eq!(reply["result"]["checks"][0]["status"], "unknown");
    assert_eq!(reply["result"]["checks"][1]["status"], "unknown");
    assert_eq!(reply["result"]["inventory"]["job"]["state"], "running");
    assert_eq!(
        reply["result"]["inventory"]["job"]["source_completeness"],
        "incomplete"
    );
    assert_eq!(reply["result"]["inventory"]["counts_as_pass"], false);
    assert_eq!(reply["result"]["vulnerability_content"]["available"], true);
    assert_eq!(
        reply["result"]["vulnerability_content"]["trust"],
        "unverified"
    );
    assert_eq!(reply["result"]["vulnerability_content"]["consumed"], false);
    assert_eq!(reply["result"]["checks"][1]["status"], "unknown");
    assert_eq!(reply["result"]["inventory"]["freshness"], "incomplete");
    r.store.lock().unwrap().module("assessment.jobs").put(
        "job:interrupted-incomplete",
        &json!({"id":"interrupted-incomplete","kind":"process_inventory","state":"completed",
            "source_completeness":"complete","result_completeness":"complete",
            "observed_at":observed_at.clone(),"processed":100,"total":100,"assessment":"inventory_only"}),
    ).unwrap();
    r.store.lock().unwrap().module("assessment.jobs").put("source:interrupted-incomplete",
        &json!((0..100).map(|pid| json!({"pid":pid})).collect::<Vec<_>>())).unwrap();
    let completed = rpc(&mut c, 3, "tools.call", json!({"tool":"assessment.status","args":{}}));
    assert_eq!(completed["result"]["inventory"]["freshness"], "complete");
    assert_eq!(completed["result"]["inventory"]["counts_as_pass"], false);
    assert_eq!(completed["result"]["status"], "unknown");
    assert!(completed["result"]["checks"].as_array().unwrap().iter().all(|check| check["status"] == "unknown"));
    r.store.lock().unwrap().module("assessment.jobs").put(
        "job:interrupted-incomplete",
        &json!({"id":"interrupted-incomplete","kind":"process_inventory","state":"completed",
            "source_completeness":"complete","result_completeness":"incomplete",
            "truncated_item_count":1,"observed_at":observed_at.clone(),
            "processed":100,"total":100,"assessment":"inventory_only"}),
    ).unwrap();
    let truncated = rpc(&mut c, 4, "tools.call", json!({"tool":"assessment.status","args":{}}));
    assert_eq!(truncated["result"]["inventory"]["freshness"], "incomplete");
    assert_eq!(truncated["result"]["inventory"]["counts_as_pass"], false);
    assert_eq!(truncated["result"]["status"], "unknown");
}

#[test]
fn file_baseline_reconcile_is_local_human_only_and_audited() {
    let r = start("file-baseline-human");
    let root = r.dir.join("selected");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("note.txt"), "content is never read").unwrap();
    let mut operator = connect(&r);
    hello_as(&mut operator, "operator:automation");
    let denied = rpc(
        &mut operator,
        1,
        "tools.call",
        json!({"tool":"file.baseline.reconcile","args":{"roots":[root.display().to_string()],"gap_detected":false}}),
    );
    assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert_eq!(
        symbiotd::file_recovery::status(&r.store.lock().unwrap().module("file.baseline")).unwrap()
            ["available"],
        false
    );
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let result = rpc(
        &mut human,
        1,
        "tools.call",
        json!({"tool":"file.baseline.reconcile","args":{"roots":[root.display().to_string()],"gap_detected":false}}),
    );
    assert_eq!(result["result"]["status"], "complete");
    assert_eq!(result["result"]["counts"]["observed"], 1);
    assert_eq!(result["result"]["paths_returned"], false);
    assert!(r.store.lock().unwrap().audit_count().unwrap() >= 1);
}
#[test]
fn docker_inventory_reconcile_is_local_human_only_and_audited() {
    let r = start("docker-inventory-human");
    let mut operator = connect(&r);
    hello_as(&mut operator, "operator:automation");
    let denied = rpc(
        &mut operator,
        1,
        "tools.call",
        json!({"tool":"docker.reconcile","args":{"gap_detected":true}}),
    );
    assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert_eq!(
        symbiotd::docker_recovery::status(&r.store.lock().unwrap().module("docker.inventory"))
            .unwrap()["available"],
        false
    );
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    let result = rpc(
        &mut human,
        1,
        "tools.call",
        json!({"tool":"docker.reconcile","args":{"gap_detected":true}}),
    );
    assert!(result.get("error").is_some());
    assert_eq!(
        symbiotd::docker_recovery::status(&r.store.lock().unwrap().module("docker.inventory"))
            .unwrap()["available"],
        false
    );
}

#[test]
fn stopping_local_watchers_requires_human_and_clears_encrypted_baselines() {
    let r = start("stop-watchers");
    {
        let guard = r.store.lock().unwrap();
        guard
            .module("file.baseline")
            .put("active", &json!({"generation":"f","roots":[],"entries":{}}))
            .unwrap();
        guard
            .module("docker.inventory")
            .put(
                "active",
                &json!({"generation":"d","containers":{},"count":0}),
            )
            .unwrap();
    }
    let mut operator = connect(&r);
    hello_as(&mut operator, "operator:automation");
    let denied = rpc(
        &mut operator,
        1,
        "tools.call",
        json!({"tool":"file.baseline.stop_watching","args":{}}),
    );
    assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_ACTOR");
    assert_eq!(
        symbiotd::file_recovery::status(&r.store.lock().unwrap().module("file.baseline")).unwrap()
            ["available"],
        true
    );
    let mut human = connect(&r);
    hello_as(&mut human, "human:local");
    for tool in ["file.baseline.stop_watching", "docker.stop_watching"] {
        let result = rpc(&mut human, 1, "tools.call", json!({"tool":tool,"args":{}}));
        assert_eq!(result["result"]["stopped"], true);
    }
    assert_eq!(
        symbiotd::file_recovery::status(&r.store.lock().unwrap().module("file.baseline")).unwrap()
            ["available"],
        false
    );
    assert_eq!(
        symbiotd::docker_recovery::status(&r.store.lock().unwrap().module("docker.inventory"))
            .unwrap()["available"],
        false
    );
    let file_status = rpc(
        &mut human,
        3,
        "tools.call",
        json!({"tool":"file.baseline.status","args":{}}),
    );
    assert_eq!(file_status["result"]["available"], false);
    assert_eq!(file_status["result"]["continuous_watching"], false);
    assert_eq!(file_status["result"]["root_count"], 0);
    assert_eq!(file_status["result"]["counts"]["observed"], 0);
    let docker_status = rpc(
        &mut human,
        4,
        "tools.call",
        json!({"tool":"docker.status","args":{}}),
    );
    assert_eq!(docker_status["result"]["available"], false);
    assert!(docker_status["result"]["daemon_available"].is_boolean());
    assert_eq!(docker_status["result"]["continuous_watching"], false);
    assert!(
        docker_status["result"]["watcher_error"].is_null()
            || docker_status["result"]["watcher_error"].is_string()
    );
    assert!(r.store.lock().unwrap().audit_count().unwrap() >= 2);
}
