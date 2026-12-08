use crate::capture::{self, Process, TcpConnection};
use chrono::Utc;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

const MAX_HISTORY: usize = 1000;

#[derive(Default)]
struct Snapshot {
    processes: Vec<Process>,
    tcp: Vec<TcpConnection>,
    process_error: Option<String>,
    tcp_error: Option<String>,
    observed_at: String,
    generation: u64,
    events: VecDeque<Value>,
    alerts: VecDeque<Value>,
    sequence: u64,
}

pub struct Monitor {
    id: String,
    hostname: String,
    snapshot: Mutex<Snapshot>,
    stop: AtomicBool,
}

fn now() -> String {
    Utc::now().to_rfc3339()
}

impl Monitor {
    pub fn new(data_dir: &Path) -> Result<Arc<Self>, String> {
        if !data_dir.is_dir() {
            return Err(format!(
                "Agent data directory is missing: {}. Run the installer first.",
                data_dir.display()
            ));
        }
        let identity = data_dir.join("agent-id");
        let id =
            match fs::read_to_string(&identity) {
                Ok(saved) if Uuid::parse_str(saved.trim()).is_ok() => saved.trim().to_owned(),
                Ok(_) => return Err(
                    "Saved Agent identity is invalid; the service will not silently replace it."
                        .into(),
                ),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    let fresh = Uuid::new_v4().to_string();
                    // create_new prevents two service instances replacing identity.
                    fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&identity)
                        .and_then(|mut file| {
                            use std::io::Write;
                            file.write_all(fresh.as_bytes())?;
                            file.sync_all()
                        })
                        .map_err(|e| format!("Could not create Agent identity: {e}"))?;
                    fresh
                }
                Err(e) => return Err(format!("Could not read Agent identity: {e}")),
            };
        let hostname = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows computer".into());
        let monitor = Arc::new(Self {
            id,
            hostname,
            snapshot: Mutex::new(Snapshot::default()),
            stop: AtomicBool::new(false),
        });
        monitor.scan();
        Ok(monitor)
    }

    pub fn start(self: &Arc<Self>) {
        let monitor = Arc::clone(self);
        std::thread::spawn(move || {
            while !monitor.stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_secs(2));
                if !monitor.stop.load(Ordering::Relaxed) {
                    monitor.scan();
                }
            }
        });
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    fn scan(&self) {
        let processes = capture::processes();
        let tcp = capture::tcp_connections();
        let mut state = self.snapshot.lock().expect("snapshot");
        let first = state.generation == 0;
        if let Ok(current) = processes {
            if !first {
                let previous: HashSet<(u32, Option<u64>)> = state
                    .processes
                    .iter()
                    .map(|p| (p.pid, p.start_ms))
                    .collect();
                for process in current
                    .iter()
                    .filter(|p| !previous.contains(&(p.pid, p.start_ms)))
                {
                    state.sequence += 1;
                    let sequence = state.sequence;
                    let observed = now();
                    state.events.push_back(
                        json!({"schema":{"version":"1.0"},"@timestamp":observed,
                            "event":{"id":format!("{}:{sequence}",self.id),"ingested":observed,
                                "kind":"event","category":"process","type":"start","action":"observed",
                                "outcome":"success","module":"capture.process_poll.windows","sequence":sequence},
                            "agent":{"id":self.id,"version":env!("CARGO_PKG_VERSION")},
                            "host":{"hostname":self.hostname},"symbiot":{"redactions":[]},
                            "process":{"pid":process.pid,"name":process.name,"ppid":process.ppid,
                                "start_ms":process.start_ms,"identity_available":process.start_ms.is_some()}}),
                    );
                }
            }
            state.processes = current;
            state.process_error = None;
        } else {
            state.process_error = processes.err();
        }
        if let Ok(current) = tcp {
            if !first {
                let previous_connections: HashSet<TcpConnection> =
                    state.tcp.iter().cloned().collect();
                let previous: HashSet<TcpConnection> = state
                    .tcp
                    .iter()
                    .filter(|row| row.state == "listen")
                    .cloned()
                    .collect();
                let names = capture::process_names(&state.processes);
                let identities: HashMap<u32, Option<u64>> = state
                    .processes
                    .iter()
                    .map(|p| (p.pid, p.start_ms))
                    .collect();
                for row in current.iter().filter(|row| {
                    row.state == "established" && !previous_connections.contains(*row)
                }) {
                    state.sequence += 1;
                    let sequence = state.sequence;
                    let observed = now();
                    state.events.push_back(json!({
                        "schema":{"version":"1.0"},"@timestamp":observed,
                        "event":{"id":format!("{}:{sequence}",self.id),"ingested":observed,
                            "kind":"event","category":"network","type":"connection","action":"connect",
                            "outcome":"success","module":"capture.tcp_poll.windows","sequence":sequence},
                        "agent":{"id":self.id,"version":env!("CARGO_PKG_VERSION")},
                        "host":{"hostname":self.hostname},"symbiot":{"redactions":[]},
                        "process":{"pid":row.pid,"name":names.get(&row.pid),
                            "start_ms":identities.get(&row.pid).copied().flatten(),
                            "identity_available":identities.get(&row.pid).copied().flatten().is_some()},
                        "network":{"transport":"tcp"},
                        "source":{"ip":row.local_address,"port":row.local_port},
                        "destination":{"ip":row.remote_address,"port":row.remote_port}
                    }));
                }
                for row in current
                    .iter()
                    .filter(|row| row.state == "listen" && !previous.contains(*row))
                {
                    if row.local_address.starts_with("127.") {
                        continue;
                    }
                    state.sequence += 1;
                    let sequence = state.sequence;
                    let program = names
                        .get(&row.pid)
                        .cloned()
                        .unwrap_or_else(|| "unknown".into());
                    let created = now();
                    state.alerts.push_back(json!({
                        "schema":{"version":"1.0"},
                        "alert":{"id":format!("{}:listener:{sequence}",self.id),"created":created,
                            "updated":created,"status":"open","severity":3,"risk_label":"WATCH",
                            "category":"network","confidence":"medium"},
                        "detector":{"type":"rule","id":"windows.new-listening-port","version":"1"},
                        "summary":{"what":format!("Port {} started listening on {}.",row.local_port,row.local_address),
                            "why":format!("The process is {} (PID {}).",program,row.pid),
                            "todo":"Check whether you expected this listener."},
                        "technical":{"title":"New listening TCP port"},
                        "evidence":{"event_ids":[],"primary":{"pid":row.pid,"local_address":row.local_address,
                            "local_port":row.local_port}},
                        "suggested_actions":[]
                    }));
                }
            }
            state.tcp = current;
            state.tcp_error = None;
        } else {
            state.tcp_error = tcp.err();
        }
        while state.events.len() > MAX_HISTORY {
            state.events.pop_front();
        }
        while state.alerts.len() > MAX_HISTORY {
            state.alerts.pop_front();
        }
        state.observed_at = now();
        state.generation += 1;
    }

    pub fn handle(&self, request: &Value, hello: &mut bool) -> Value {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");
        let params = request.get("params").cloned().unwrap_or_else(|| json!({}));
        if request.get("jsonrpc").and_then(Value::as_str) != Some("2.0")
            || method.is_empty()
            || id.is_null()
        {
            return failure(
                id,
                "INVALID_REQUEST",
                "Expected a JSON-RPC 2.0 request with an ID and method.",
            );
        }
        if method == "system.hello" {
            if params.get("protocol").and_then(Value::as_str) != Some("1.0") {
                return failure(id, "PROTOCOL_VERSION", "This Agent speaks protocol 1.0.");
            }
            *hello = true;
            return success(
                id,
                json!({"protocol":"1.0","agent":{
                "id":self.id,"hostname":self.hostname,"version":env!("CARGO_PKG_VERSION"),"platform":"windows"},
                "role":"owner","features":[],"remote_operator_enabled":false}),
            );
        }
        if !*hello {
            return failure(id, "HELLO_REQUIRED", "Call system.hello first.");
        }
        let state = self.snapshot.lock().expect("snapshot");
        match method {
            "system.ping" => success(id, json!({"pong":true})),
            "system.status" => success(
                id,
                json!({
                    "platform":"windows","capture":"capturing","latency":{"net_ms":0,"proc_ms":0},
                    "modules":[],"dropped":0,"kill_switch":"off","active_profile":"windows-monitor",
                    "version":env!("CARGO_PKG_VERSION"),"remote_operator_enabled":false,
                    "cloud_sources_enabled":false,"deep_inspection":{"enabled":false,"apps":0},
                    "route_probes_enabled":false,"geo":crate::geo::status(),
                    "capabilities":{
                        "process":{"status":if state.process_error.is_none(){"degraded"}else{"unavailable"},
                            "reason":state.process_error.as_deref().unwrap_or("2-second process polling can miss short-lived processes; ETW is not active.")},
                        "tcp":{"status":if state.tcp_error.is_none(){"available"}else{"unavailable"},
                            "reason":state.tcp_error.as_deref().unwrap_or("IPv4 TCP table polling every 2 seconds; short connections may be missed.")},
                        "actions":{"status":"unavailable","reason":"Windows Agent is monitoring-only."}
                    }
                }),
            ),
            "events.query" => success(
                id,
                json!({"items":state.events.iter().rev().take(limit(&params)).cloned().collect::<Vec<_>>(),"cursor":null}),
            ),
            "alerts.query" => success(
                id,
                json!({"items":state.alerts.iter().rev().take(limit(&params)).cloned().collect::<Vec<_>>(),"cursor":null}),
            ),
            "tools.list" => success(
                id,
                json!({"tools":[
                    descriptor("system_map.get_process_tree","Process tree","Current Windows process tree (polling snapshot)"),
                    descriptor("network.process_rollup","TCP connections","Current IPv4 TCP connections by process"),
                    descriptor("destinations.list","Destinations","Current IPv4 remote addresses"),
                    descriptor("network.group_destinations","Program destinations","Current IPv4 endpoints for selected process identities")
                ]}),
            ),
            "tools.call" => match params.get("tool").and_then(Value::as_str) {
                Some("system_map.get_process_tree") if state.process_error.is_none() => {
                    success(id, process_tree(&state, &self.id))
                }
                Some("network.process_rollup") if state.tcp_error.is_none() => {
                    success(id, rollups(&state))
                }
                Some("destinations.list") if state.tcp_error.is_none() => {
                    success(id, destinations(&state, limit(&params["args"]), None))
                }
                Some("network.group_destinations")
                    if state.tcp_error.is_none() && state.process_error.is_none() =>
                {
                    let Some(items) = params["args"]["processes"]
                        .as_array()
                        .filter(|items| items.len() <= 5000)
                    else {
                        return failure(
                            id,
                            "INVALID_ARGS",
                            "Expected at most 5,000 process identities.",
                        );
                    };
                    let mut identities = HashSet::new();
                    for item in items {
                        let pid = item["pid"]
                            .as_u64()
                            .and_then(|value| u32::try_from(value).ok());
                        let (Some(pid), Some(start)) = (pid, item["start_ms"].as_u64()) else {
                            return failure(
                                id,
                                "INVALID_ARGS",
                                "Process identity requires pid and start_ms.",
                            );
                        };
                        identities.insert((pid, start));
                    }
                    success(id, destinations(&state, 1000, Some(&identities)))
                }
                _ => failure(
                    id,
                    "UNAVAILABLE",
                    "This tool is unavailable on the Windows monitoring Agent.",
                ),
            },
            "events.subscribe" | "events.unsubscribe" => failure(
                id,
                "UNAVAILABLE",
                "Live event push is not active; use events.query.",
            ),
            _ => failure(
                id,
                "UNAVAILABLE",
                "This method is unavailable on the Windows monitoring Agent.",
            ),
        }
    }
}

fn limit(params: &Value) -> usize {
    params
        .get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(200)
        .clamp(1, 1000) as usize
}
fn descriptor(name: &str, title: &str, description: &str) -> Value {
    json!({"name":name,"title":title,"description":description,"technical":description,
        "input_schema":{"type":"object"},"output_schema":{"type":"object"},
        "effect":"read","category":"read","reversible":false,"idempotent":true,
        "timeout_ms":30000,"actors":["human","copilot"],"remote":true,
        "dry_run":false,"since":"0.1.0"})
}
fn success(id: Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}
fn failure(id: Value, code: &str, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message,
        "data":{"code":code,"outcome":"not_admitted","retryable":false,"retry":"never"}}})
}

fn process_tree(state: &Snapshot, id: &str) -> Value {
    let known: HashMap<_, _> = state.processes.iter().map(|p| (p.pid, p)).collect();
    let parent = |process: &Process| {
        known.get(&process.ppid).filter(|parent| {
            process.ppid != 0
                && process.ppid != process.pid
                && !matches!((parent.start_ms, process.start_ms),
                    (Some(parent_start), Some(start)) if parent_start > start)
        })
    };
    let mut children: HashMap<u32, Vec<&Process>> = HashMap::new();
    let mut roots = Vec::new();
    for process in &state.processes {
        if let Some(parent) = parent(process) {
            children.entry(parent.pid).or_default().push(process);
        } else {
            roots.push(process);
        }
    }

    fn node(
        process: &Process,
        children: &mut HashMap<u32, Vec<&Process>>,
        visited: &mut HashSet<u32>,
        depth: usize,
    ) -> Option<Value> {
        if !visited.insert(process.pid) {
            return None;
        }
        // Each tree level adds a JSON object and array. Leave room for the RPC envelope.
        let nested = if depth < 48 {
            children
                .remove(&process.pid)
                .unwrap_or_default()
                .into_iter()
                .filter_map(|child| node(child, children, visited, depth + 1))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        Some(json!({"pid":process.pid,"start_ms":process.start_ms,
            "identity_available":process.start_ms.is_some(),"name":process.name,
            "description":"Windows process snapshot","children":nested}))
    }

    let mut visited = HashSet::new();
    // Emit processes behind a stale cycle or a depth limit as additional roots.
    let roots: Vec<_> = roots
        .into_iter()
        .chain(&state.processes)
        .filter_map(|process| node(process, &mut children, &mut visited, 0))
        .collect();
    json!({"items":roots,"process_count":state.processes.len(),"complete":true,
        "observed_at":state.observed_at,"inventory":{"generation":format!("{id}:{}",state.generation),
            "sequence":state.generation,"observed_at":state.observed_at,"completeness":"complete",
            "item_count":state.processes.len()}})
}

fn rollups(state: &Snapshot) -> Value {
    let names = capture::process_names(&state.processes);
    let identities: HashMap<u32, Option<u64>> = state
        .processes
        .iter()
        .map(|p| (p.pid, p.start_ms))
        .collect();
    let mut by_pid: HashMap<u32, Vec<&TcpConnection>> = HashMap::new();
    for row in &state.tcp {
        by_pid.entry(row.pid).or_default().push(row);
    }
    let mut items: Vec<Value> = by_pid.into_iter().map(|(pid, rows)| {
        let open = rows.iter().filter(|row| row.state == "established").count();
        let destinations: HashSet<&str> = rows.iter().filter(|row| row.state != "listen" && row.remote_address != "0.0.0.0")
            .map(|row|row.remote_address.as_str()).collect();
        let destination_count = destinations.len();
        json!({"pid":pid,"start_ms":identities.get(&pid).copied().flatten(),"executable":names.get(&pid).cloned().unwrap_or_else(||"unknown".into()),
            "exe_hash":null,"destinations":destinations,"bytes_available":false,"self":false,
            "exited_at":null,"connections":{"open":open,"total":open},
            "unique_destinations":destination_count,"bytes":null,
            "verdicts":null,"line":"Current TCP snapshot; byte counts and verdicts unavailable."})
    }).collect();
    items.sort_by(|a, b| {
        b["connections"]["open"]
            .as_u64()
            .cmp(&a["connections"]["open"].as_u64())
    });
    json!({"items":items})
}

fn destinations(state: &Snapshot, limit: usize, scope: Option<&HashSet<(u32, u64)>>) -> Value {
    let processes: HashMap<_, _> = state.processes.iter().map(|p| (p.pid, p)).collect();
    let mut rows = std::collections::BTreeMap::<&str, Vec<&TcpConnection>>::new();
    for row in &state.tcp {
        if row.state != "listen"
            && row.remote_address != "0.0.0.0"
            && scope.is_none_or(|scope| {
                processes
                    .get(&row.pid)
                    .and_then(|process| process.start_ms)
                    .is_some_and(|start| scope.contains(&(row.pid, start)))
            })
        {
            rows.entry(&row.remote_address).or_default().push(row);
        }
    }
    let truncated = rows.len() > limit;
    let items: Vec<Value> = rows
        .into_iter()
        .take(limit)
        .map(|(ip, connections)| {
            let pids: std::collections::BTreeSet<_> =
                connections.iter().map(|row| row.pid).collect();
            let programs: Vec<_> = pids
                .into_iter()
                .filter_map(|pid| processes.get(&pid))
                .map(|p| json!({"pid":p.pid,"start_ms":p.start_ms,"executable":p.name}))
                .collect();
            let mut item = json!({"ip":ip,"last_seen":state.observed_at,"verdict":null,
            "times_seen":connections.len(),"programs":programs,"geo":{},
            "why":"Current IPv4 TCP snapshot. Counts reflect connections in this snapshot."});
            crate::geo::enrich(&mut item);
            item
        })
        .collect();
    json!({"items":items,"truncated":truncated})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globe_keeps_local_endpoints_and_rejects_stale_process_identity() {
        let state = Snapshot {
            processes: vec![Process {
                pid: 7,
                ppid: 0,
                name: "probe.exe".into(),
                start_ms: Some(80),
            }],
            tcp: vec![TcpConnection {
                pid: 7,
                local_address: "127.0.0.1".into(),
                local_port: 1234,
                remote_address: "127.0.0.1".into(),
                remote_port: 4321,
                state: "established".into(),
            }],
            ..Snapshot::default()
        };
        let stale = HashSet::from([(7, 79)]);
        assert_eq!(destinations(&state, 10, Some(&stale))["items"], json!([]));
        let current = HashSet::from([(7, 80)]);
        let observed = destinations(&state, 10, Some(&current));
        assert_eq!(observed["items"][0]["location_kind"], "local");
        assert_eq!(
            observed["items"][0]["programs"][0]["executable"],
            "probe.exe"
        );
        assert!(observed["items"][0]["geo"]["latitude"].is_null());
    }

    #[test]
    fn windows_tree_serializes_idle_deep_and_recycled_processes_once() {
        let process = |pid, ppid| Process {
            pid,
            ppid,
            name: format!("process-{pid}"),
            start_ms: Some(u64::from(pid)),
        };
        let mut processes = vec![process(0, 0), process(1, 0)];
        processes.extend((2..90).map(|pid| process(pid, pid - 1)));
        processes.push(process(100, 101));
        processes.push(process(101, 100));
        let state = Snapshot {
            processes,
            ..Snapshot::default()
        };
        let frame = process_tree(&state, "fixture").to_string();
        let decoded: Value = serde_json::from_str(&frame).expect("bounded JSON depth");
        fn collect(nodes: &Value, seen: &mut HashSet<u64>) {
            for node in nodes.as_array().unwrap() {
                assert!(seen.insert(node["pid"].as_u64().unwrap()));
                collect(&node["children"], seen);
            }
        }
        let mut seen = HashSet::new();
        collect(&decoded["items"], &mut seen);
        assert_eq!(seen.len(), state.processes.len());
    }

    #[test]
    fn a_client_must_identify_itself_before_reading_and_writes_are_unavailable() {
        let monitor = Monitor {
            id: Uuid::new_v4().to_string(),
            hostname: "fixture".into(),
            snapshot: Mutex::new(Snapshot::default()),
            stop: AtomicBool::new(false),
        };
        let mut hello = false;
        let status = json!({"jsonrpc":"2.0","id":1,"method":"system.status","params":{}});
        assert_eq!(
            monitor.handle(&status, &mut hello)["error"]["code"],
            "HELLO_REQUIRED"
        );
        let greeting = json!({"jsonrpc":"2.0","id":2,"method":"system.hello",
            "params":{"protocol":"1.0","actor":"human:ssh-app"}});
        assert_eq!(
            monitor.handle(&greeting, &mut hello)["result"]["agent"]["platform"],
            "windows"
        );
        let write = json!({"jsonrpc":"2.0","id":3,"method":"actions.confirm","params":{}});
        assert_eq!(
            monitor.handle(&write, &mut hello)["error"]["code"],
            "UNAVAILABLE"
        );
    }
}
