//! `mock-agent` — a fake Symbiot Agent for App builders.
//!
//! Spec: `00-foundation/mocks/mock-agent.md`. Protocol:
//! `00-foundation/contracts/app-agent-protocol.md` v1 — JSON-RPC 2.0, UTF-8,
//! newline-delimited, one object per line, 4 MB cap.
//!
//! This is the increment 0 subset (see README). It touches no OS state, loads
//! no eBPF and needs no root.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PROTOCOL: &str = "1.0";
const AGENT_VERSION: &str = "0.1.0";
/// app-agent-protocol.md §1: max message size 4 MB.
const MAX_MSG: usize = 4 * 1024 * 1024;
/// tool-api.md §3: events.query limit is capped at 1000.
const MAX_LIMIT: u64 = 1000;

#[derive(Clone)]
struct Cfg {
    socket: String,
    fixtures: String,
    scenario: String,
    speed: u64,
    role: String,
    latency_ms: u64,
    drop_after: Option<u64>,
    slow_subscriber: bool,
    once: bool,
}

/// One fixture event plus the relative offset it is delivered at. `_t_ms` is
/// stripped before delivery (fixtures.md §3), so it is kept out of `value`.
struct Ev {
    t_ms: u64,
    value: Value,
}

struct Scenario {
    agent_id: String,
    hostname: String,
    events: Vec<Ev>,
}

fn arg(args: &[String], key: &str, default: &str) -> String {
    args.iter()
        .position(|a| a == &format!("--{key}"))
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

fn flag(args: &[String], key: &str) -> bool {
    args.iter().any(|a| a == &format!("--{key}"))
}

fn now_rfc3339() -> String {
    // Enough for a mock: seconds plus microseconds, UTC, as the schema wants.
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let secs = d.as_secs() as i64;
    let us = d.subsec_micros();
    let days = secs / 86_400;
    let rem = secs % 86_400;
    // civil_from_days, Howard Hinnant's algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as i64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let mm = if mp < 10 { mp + 3 } else { mp - 9 };
    let yy = if mm <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:06}Z",
        yy, mm, dd, rem / 3600, (rem % 3600) / 60, rem % 60, us
    )
}

fn load_scenario(cfg: &Cfg) -> Result<Scenario, String> {
    let dir = format!("{}/scenarios/{}", cfg.fixtures, cfg.scenario);
    let path = format!("{dir}/events.jsonl");
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("cannot read {path}: {e}"))?;

    let mut events = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut v: Value = serde_json::from_str(line)
            .map_err(|e| format!("{path}:{} is not JSON: {e}", n + 1))?;
        // _t_ms is fixture metadata, not part of the event contract.
        let t_ms = v
            .as_object_mut()
            .and_then(|o| o.remove("_t_ms"))
            .and_then(|t| t.as_u64())
            .ok_or_else(|| format!("{path}:{} has no numeric _t_ms", n + 1))?;
        events.push(Ev { t_ms, value: v });
    }
    if events.is_empty() {
        return Err(format!("{path} has no events"));
    }
    // Delivery order is by offset; event.sequence must be monotonic in it.
    events.sort_by_key(|e| e.t_ms);
    for (i, e) in events.iter().enumerate() {
        let seq = e.value["event"]["sequence"].as_u64().unwrap_or(0);
        if seq != (i + 1) as u64 {
            return Err(format!(
                "{path}: event.sequence must be monotonic in delivery order; \
                 line {} of the sorted stream has sequence {}",
                i + 1,
                seq
            ));
        }
    }
    let agent_id = events[0]["agent"]["id"]
        .as_str()
        .unwrap_or("00000000-0000-4000-8000-000000000000")
        .to_string();
    let hostname = events[0]["host"]["hostname"]
        .as_str()
        .unwrap_or("mock-host")
        .to_string();
    Ok(Scenario { agent_id, hostname, events })
}

impl std::ops::Index<&str> for Ev {
    type Output = Value;
    fn index(&self, k: &str) -> &Value {
        &self.value[k]
    }
}

fn err(id: Value, code: i64, message: &str, data_code: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,
           "error":{"code":code,"message":message,"data":{"code":data_code}}})
}

fn ok(id: Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

struct Conn {
    hello: bool,
    subs: HashMap<String, Arc<AtomicBool>>,
    next_sub: u64,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if flag(&args, "help") || flag(&args, "h") {
        eprintln!(
            "mock-agent — fake Symbiot Agent (increment 0 subset)\n\
             \n  --socket <path>      default /tmp/symbiot-mock.sock\
             \n  --fixtures <dir>     default tools/fixtures\
             \n  --scenario <name>    default quiet_day\
             \n  --speed <1..100>     default 1\
             \n  --role owner|viewer  default owner\
             \n  --latency <ms>       added to every response\
             \n  --drop-after <sec>   close connections after N seconds\
             \n  --slow-subscriber    one event per push, 250 ms apart\
             \n  --once               serve one connection then exit"
        );
        return;
    }
    let speed: u64 = arg(&args, "speed", "1").parse().unwrap_or(1);
    let cfg = Cfg {
        socket: arg(&args, "socket", "/tmp/symbiot-mock.sock"),
        fixtures: arg(&args, "fixtures", "tools/fixtures"),
        scenario: arg(&args, "scenario", "quiet_day"),
        speed: speed.clamp(1, 100),
        role: arg(&args, "role", "owner"),
        latency_ms: arg(&args, "latency", "0").parse().unwrap_or(0),
        drop_after: args
            .iter()
            .position(|a| a == "--drop-after")
            .and_then(|i| args.get(i + 1))
            .and_then(|s| s.parse().ok()),
        slow_subscriber: flag(&args, "slow-subscriber"),
        once: flag(&args, "once"),
    };

    let scenario = match load_scenario(&cfg) {
        Ok(s) => Arc::new(s),
        Err(e) => {
            eprintln!("mock-agent: {e}");
            std::process::exit(2);
        }
    };
    let registry = load_registry(&cfg.fixtures);

    let _ = std::fs::remove_file(&cfg.socket);
    let listener = match UnixListener::bind(&cfg.socket) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("mock-agent: cannot bind {}: {e}", cfg.socket);
            std::process::exit(2);
        }
    };
    let started = Instant::now();
    println!(
        "MOCK_AGENT_READY {}",
        json!({"socket": cfg.socket, "scenario": cfg.scenario,
               "events": scenario.events.len(), "tools": registry.len(),
               "speed": cfg.speed, "role": cfg.role,
               "startup_ms": started.elapsed().as_millis()})
    );

    let dropped = Arc::new(AtomicU64::new(0));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let (cfg, sc, reg, dr) =
            (cfg.clone(), scenario.clone(), registry.clone(), dropped.clone());
        let serve_once = cfg.once;
        let h = std::thread::spawn(move || serve(stream, cfg, sc, reg, dr));
        if serve_once {
            let _ = h.join();
            break;
        }
    }
    let _ = std::fs::remove_file(&cfg.socket);
}

fn load_registry(fixtures: &str) -> Arc<Vec<Value>> {
    let dir = format!("{fixtures}/tools");
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        let mut paths: Vec<_> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
        paths.sort();
        for p in paths {
            if p.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            match std::fs::read_to_string(&p).map(|t| serde_json::from_str::<Value>(&t)) {
                Ok(Ok(v)) => out.push(v),
                _ => eprintln!("mock-agent: skipping unreadable descriptor {p:?}"),
            }
        }
    } else {
        eprintln!("mock-agent: no tool descriptors at {dir}");
    }
    Arc::new(out)
}

fn serve(
    stream: UnixStream,
    cfg: Cfg,
    sc: Arc<Scenario>,
    reg: Arc<Vec<Value>>,
    dropped: Arc<AtomicU64>,
) {
    let opened = Instant::now();
    let w = Arc::new(Mutex::new(stream.try_clone().expect("clone")));
    let reader = BufReader::new(stream);
    let mut conn = Conn { hello: false, subs: HashMap::new(), next_sub: 0 };

    for line in reader.lines() {
        if let Some(sec) = cfg.drop_after {
            if opened.elapsed() >= Duration::from_secs(sec) {
                break; // fault injection: the App must reconnect with backoff
            }
        }
        let Ok(line) = line else { break };
        if line.len() > MAX_MSG {
            let _ = send(&w, &err(Value::Null, -32600, "message exceeds 4 MB", "INVALID_ARGS"));
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        if cfg.latency_ms > 0 {
            std::thread::sleep(Duration::from_millis(cfg.latency_ms));
        }
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => {
                let _ = send(&w, &err(Value::Null, -32700, "parse error", "INVALID_ARGS"));
                continue;
            }
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(json!({}));

        // app-agent-protocol.md §4: no other method is accepted before hello.
        if !conn.hello && method != "system.hello" {
            let _ = send(&w, &err(id, -32000, "system.hello must come first", "NOT_AUTHENTICATED"));
            continue;
        }

        let reply = match method {
            "system.hello" => {
                let client_proto = params["protocol"].as_str().unwrap_or("");
                if !client_proto.is_empty() && !client_proto.starts_with("1.") {
                    err(id.clone(), -32001,
                        &format!("this agent speaks {PROTOCOL}, client asked for {client_proto}"),
                        "PROTOCOL_VERSION")
                } else {
                    conn.hello = true;
                    ok(id.clone(), json!({
                        "protocol": PROTOCOL,
                        "agent": {"id": sc.agent_id, "hostname": sc.hostname,
                                  "version": AGENT_VERSION},
                        "role": cfg.role,
                        "features": ["subscriptions"],
                        "remote_operator_enabled": false
                    }))
                }
            }
            "system.ping" => ok(id.clone(), json!({"pong": now_rfc3339()})),
            "system.status" => ok(id.clone(), json!({
                "capture": "capturing",
                "latency": {"net_ms": 3, "proc_ms": 1},
                "modules": reg_modules(&reg),
                "dropped": dropped.load(Ordering::Relaxed),
                "kill_switch": "off",
                "active_profile": "balanced",
                "version": AGENT_VERSION,
                "remote_operator_enabled": false,
                "cloud_sources_enabled": false,
                "deep_inspection": {"enabled": false, "apps": 0},
                "route_probes_enabled": false
            })),
            "tools.list" => ok(id.clone(), json!({"tools": *reg})),
            "events.query" => match events_query(&sc, &params) {
                Ok(v) => ok(id.clone(), v),
                Err((c, m)) => err(id.clone(), -32602, &m, c),
            },
            "events.subscribe" => {
                conn.next_sub += 1;
                let sub_id = format!("sub-{}", conn.next_sub);
                let alive = Arc::new(AtomicBool::new(true));
                conn.subs.insert(sub_id.clone(), alive.clone());
                spawn_replay(w.clone(), sc.clone(), cfg.clone(), sub_id.clone(),
                             alive, dropped.clone());
                ok(id.clone(), json!({"subscription": sub_id}))
            }
            "events.unsubscribe" => {
                let s = params["subscription"].as_str().unwrap_or("");
                match conn.subs.remove(s) {
                    Some(a) => {
                        a.store(false, Ordering::Relaxed);
                        ok(id.clone(), json!({"ok": true}))
                    }
                    None => err(id.clone(), -32602, "no such subscription", "NOT_FOUND"),
                }
            }
            // Everything else is deliberately absent rather than faked: an
            // empty success is what teaches the App to rely on something that
            // was never built.
            other => err(id.clone(), -32601,
                         &format!("{other} is not implemented by mock-agent \
                                   (increment 0 subset; see its README)"),
                         "NOT_FOUND"),
        };

        if !id.is_null() || reply.get("error").is_some() {
            if send(&w, &reply).is_err() {
                break;
            }
        }
    }
    for (_, a) in conn.subs {
        a.store(false, Ordering::Relaxed);
    }
}

fn reg_modules(reg: &[Value]) -> Value {
    // One pseudo-module per tool namespace, healthy. The mock has no modules;
    // this is the shape system.status promises, not a claim about anything.
    let mut seen: Vec<String> = Vec::new();
    for t in reg {
        if let Some(n) = t["name"].as_str() {
            let ns = n.split('.').next().unwrap_or(n).to_string();
            if !seen.contains(&ns) {
                seen.push(ns);
            }
        }
    }
    Value::Array(
        seen.into_iter()
            .map(|id| json!({"id": id, "enabled": true, "health": "ok", "last_error": null}))
            .collect(),
    )
}

fn events_query(sc: &Scenario, params: &Value) -> Result<Value, (&'static str, String)> {
    let limit = match params.get("limit") {
        None => 200,
        Some(v) => {
            let n = v.as_u64().ok_or(("INVALID_ARGS", "limit must be an integer".into()))?;
            if n == 0 || n > MAX_LIMIT {
                return Err(("INVALID_ARGS",
                            format!("limit must be 1..{MAX_LIMIT} (tool-api.md §3)")));
            }
            n
        }
    };
    let desc = params["order"].as_str().unwrap_or("desc") == "desc";
    let from_seq: u64 = params["cursor"].as_str().and_then(|c| c.parse().ok()).unwrap_or(0);

    let mut idx: Vec<usize> = (0..sc.events.len()).collect();
    if desc {
        idx.reverse();
    }
    let picked: Vec<&Value> = idx
        .into_iter()
        .map(|i| &sc.events[i].value)
        .filter(|e| e["event"]["sequence"].as_u64().unwrap_or(0) > from_seq || from_seq == 0)
        .take(limit as usize)
        .collect();

    let next = picked
        .last()
        .and_then(|e| e["event"]["sequence"].as_u64())
        .map(|s| s.to_string());
    Ok(json!({
        "items": picked,
        "cursor": next,
        "total": sc.events.len(),
        "truncated": picked.len() as u64 == limit
    }))
}

fn spawn_replay(
    w: Arc<Mutex<UnixStream>>,
    sc: Arc<Scenario>,
    cfg: Cfg,
    sub: String,
    alive: Arc<AtomicBool>,
    dropped: Arc<AtomicU64>,
) {
    std::thread::spawn(move || {
        let t0 = Instant::now();
        let mut i = 0usize;
        let mut batch: Vec<Value> = Vec::new();
        while i < sc.events.len() {
            if !alive.load(Ordering::Relaxed) {
                return;
            }
            let due = Duration::from_millis(sc.events[i].t_ms / cfg.speed);
            let waited = t0.elapsed();
            if waited < due {
                std::thread::sleep((due - waited).min(Duration::from_millis(200)));
                continue;
            }
            batch.push(sc.events[i].value.clone());
            i += 1;
            let flush = cfg.slow_subscriber || batch.len() >= 50 || i == sc.events.len();
            if flush && !batch.is_empty() {
                let note = json!({"jsonrpc":"2.0","method":"events.push",
                    "params":{"subscription": sub, "items": batch,
                              "dropped": dropped.load(Ordering::Relaxed)}});
                if send(&w, &note).is_err() {
                    return;
                }
                batch.clear();
                if cfg.slow_subscriber {
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
        }
    });
}

fn send(w: &Arc<Mutex<UnixStream>>, v: &Value) -> std::io::Result<()> {
    // One JSON object per line, no embedded newlines (app-agent-protocol.md §1).
    let mut s = serde_json::to_string(v).expect("serialize");
    debug_assert!(!s.contains('\n'));
    s.push('\n');
    let mut g = w.lock().expect("write lock");
    g.write_all(s.as_bytes())?;
    g.flush()
}
