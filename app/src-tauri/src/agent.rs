//! Native Agent transport over newline-delimited JSON-RPC on a Unix socket.
//!
//! One connection PER MACHINE, keyed by the machine id the App gives it. A
//! second machine is another Agent — on a VPS or another PC — reached through
//! a forwarded socket (`ssh -L /tmp/vps.sock:/run/symbiot/symbiotd.sock`).
//! Each connection owns its own reader thread, waiters and subscriptions,
//! because the Agent frees a connection's subscriptions when it drops: one
//! shared socket would make one machine's unsubscribe cancel another's feed.
//!
//! The desktop connection identifies the local OS user's UI as human. This
//! identity does not confirm an action: the frontend still sends actions.confirm
//! only after the supplied confirmation dialog is accepted, and the Agent owns
//! every permission gate. Socket I/O runs off the webview thread; serialized
//! writes preserve framing while reply IDs allow calls to complete independently.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Runtime, State};

/// How long a call waits for its answer before giving up.
///
/// A window that hangs on a dead socket looks like a frozen App, and the user
/// has no way to tell those apart. 30 s is longer than any read this Agent
/// serves and shorter than anyone's patience.
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// Where the Agent listens, in the order worth trying.
///
/// The historical /tmp socket is LAST so packaged installs prefer the system
/// service. Debug builds first try their own private GPT checkout after an
/// explicit override; release builds never add a developer checkout path.
fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("SYMBIOT_SOCKET") {
        out.push(PathBuf::from(p));
    }
    // Debug builds belong to this GPT checkout. Prefer its private Agent to
    // a system Agent which may be an older build or run as root. Release builds
    // never embed a developer workspace as a connection candidate.
    #[cfg(debug_assertions)]
    out.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.local/state/symbiotd.sock"));
    out.push(PathBuf::from("/run/symbiot/symbiotd.sock"));
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        out.push(PathBuf::from(dir).join("symbiot/symbiotd.sock"));
    }
    out.push(PathBuf::from("/tmp/symbiot-gpt/symbiotd.sock"));
    out
}

type Waiters = Arc<Mutex<HashMap<u64, Sender<Result<Value, Value>>>>>;

/// The machine the window itself runs on. Always present, never removable,
/// and the only one a PTY can belong to — the desktop owns the terminal, so
/// `terminal.session` is asked of this Agent and no other.
pub const LOCAL_ID: &str = "local";

struct Conn {
    write: Mutex<UnixStream>,
    /// A second handle on the same socket, kept only so `agent_disconnect`
    /// can shut it down. Removing the connection from the map is not enough:
    /// the reader thread stays blocked in `lines()` and the far Agent keeps
    /// producing batches for a window that stopped listening.
    shutdown: UnixStream,
    next_id: AtomicU64,
    waiters: Waiters,
    path: PathBuf,
    alive: Arc<AtomicBool>,
}

#[derive(Default, Clone)]
pub struct AgentState {
    conns: Arc<Mutex<HashMap<String, Arc<Conn>>>>,
}

impl AgentState {
    fn get(&self, machine: &str) -> Option<Arc<Conn>> {
        self.conns.lock().expect("conns").get(machine).cloned()
    }
}

fn rpc_error(code: &str, message: String) -> Value {
    json!({ "code": code, "message": message })
}

/// Read lines forever, handing each one to its waiter or to the window.
///
/// `events.push` has no id: it is the Agent's own notification, and it goes
/// to the webview as an event rather than being queued, so a subscription is
/// live rather than polled.
fn pump<R: Runtime>(
    app: AppHandle<R>,
    machine: String,
    read: UnixStream,
    waiters: Waiters,
    alive: Arc<AtomicBool>,
) {
    let reader = BufReader::new(read);
    for line in reader.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            // A line this process cannot parse is skipped, not fatal: ending
            // the loop would take every later message down with it.
            continue;
        };
        if let Some(id) = msg.get("id").and_then(Value::as_u64) {
            let waiter = waiters.lock().expect("waiters").remove(&id);
            if let Some(tx) = waiter {
                let out = match msg.get("error") {
                    Some(e) if !e.is_null() => Err(e.clone()),
                    _ => Ok(msg.get("result").cloned().unwrap_or(Value::Null)),
                };
                let _ = tx.send(out);
            }
            continue;
        }
        if msg.get("method").and_then(Value::as_str) == Some("events.push") {
            // Tagged with the machine, so one Agent's events cannot be read
            // as another's. The key is INJECTED into the existing params
            // rather than wrapping them: a reader that does not know about
            // machines yet still finds `subscription` and `items` where they
            // have always been.
            let mut params = msg.get("params").cloned().unwrap_or(Value::Null);
            if let Some(obj) = params.as_object_mut() {
                obj.insert("machine".into(), json!(machine));
            }
            let _ = app.emit("symbiot://push", params);
        }
    }
    alive.store(false, Ordering::Relaxed);
    // The socket closed. Every waiter is told, rather than left to time out
    // one by one — a disconnect is a fact the App can act on at once.
    let mut map = waiters.lock().expect("waiters");
    for (_, tx) in map.drain() {
        let _ = tx.send(Err(rpc_error(
            "TRANSPORT",
            "the Agent closed the connection".into(),
        )));
    }
    let _ = app.emit("symbiot://closed", json!({"machine": machine}));
}

fn send(conn: &Conn, method: &str, params: &Value) -> Result<Value, Value> {
    let id = conn.next_id.fetch_add(1, Ordering::Relaxed);
    let (tx, rx) = channel();
    conn.waiters.lock().expect("waiters").insert(id, tx);

    let line =
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string() + "\n";
    let mut w = conn.write.lock().expect("socket writer");
    if let Err(e) = w.write_all(line.as_bytes()).and_then(|_| w.flush()) {
        conn.waiters.lock().expect("waiters").remove(&id);
        return Err(rpc_error("TRANSPORT", e.to_string()));
    }

    drop(w);
    match rx.recv_timeout(CALL_TIMEOUT) {
        Ok(result) => result,
        Err(_) => {
            conn.waiters.lock().expect("waiters").remove(&id);
            Err(rpc_error(
                "TIMEOUT",
                format!("no answer from the Agent in {}s", CALL_TIMEOUT.as_secs()),
            ))
        }
    }
}

/// Connect and say hello. Returns the Agent's own hello reply.
#[tauri::command]
pub async fn agent_connect<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AgentState>,
    machine: Option<String>,
    socket: Option<String>,
) -> Result<Value, Value> {
    let owned = state.inner().clone();
    let machine = machine.unwrap_or_else(|| LOCAL_ID.to_string());
    tauri::async_runtime::spawn_blocking(move || connect_sync(app, &owned, machine, socket))
        .await
        .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?
}

fn connect_sync<R: Runtime>(
    app: AppHandle<R>,
    state: &AgentState,
    machine: String,
    socket: Option<String>,
) -> Result<Value, Value> {
    let mut guard = state.conns.lock().expect("conns");
    if let Some(existing) = guard
        .get(&machine)
        .filter(|c| c.alive.load(Ordering::Relaxed))
    {
        // Already connected TO THIS MACHINE: say hello again rather than
        // opening a second socket to it. Two connections to one Agent would
        // mean two subscription sets, and it frees a connection's
        // subscriptions when that connection drops.
        return send(existing, "system.hello", &hello_params());
    }

    // Only the local machine gets a search. Another machine is reached at the
    // path the user gave for it, and falling back to a local socket when that
    // path is dead would silently show this machine's data under the other
    // machine's name — the one mistake a fleet view must never make.
    let paths: Vec<PathBuf> = match socket {
        Some(p) => vec![PathBuf::from(p)],
        None if machine == LOCAL_ID => candidates(),
        None => {
            return Err(rpc_error(
                "INVALID_ARGS",
                format!("machine \"{machine}\" has no socket path"),
            ))
        }
    };
    let mut last = String::new();
    for path in &paths {
        match UnixStream::connect(path) {
            Ok(stream) => {
                let read = stream
                    .try_clone()
                    .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?;
                let waiters: Waiters = Arc::new(Mutex::new(HashMap::new()));
                let alive = Arc::new(AtomicBool::new(true));
                let shutdown = stream
                    .try_clone()
                    .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?;
                let conn = Conn {
                    write: Mutex::new(stream),
                    shutdown,
                    next_id: AtomicU64::new(1),
                    waiters: Arc::clone(&waiters),
                    path: path.clone(),
                    alive: alive.clone(),
                };
                let handle = app.clone();
                let tag = machine.clone();
                std::thread::spawn(move || pump(handle, tag, read, waiters, alive));
                let hello = send(&conn, "system.hello", &hello_params())?;
                guard.insert(machine, Arc::new(conn));
                return Ok(hello);
            }
            Err(e) => last = format!("{}: {e}", path.display()),
        }
    }
    Err(rpc_error(
        "NOT_FOUND",
        format!("no Agent socket could be opened ({last})"),
    ))
}

impl AgentState {
    #[cfg(test)]
    pub(crate) fn terminal_test_connect(path:&str)->Self{
        let stream=UnixStream::connect(path).unwrap();let read=stream.try_clone().unwrap();let waiters:Waiters=Arc::new(Mutex::new(HashMap::new()));let replies=waiters.clone();
        std::thread::spawn(move||{for line in BufReader::new(read).lines(){let Ok(line)=line else{break};let Ok(message)=serde_json::from_str::<Value>(&line)else{continue};if let Some(id)=message["id"].as_u64(){if let Some(tx)=replies.lock().unwrap().remove(&id){let _=tx.send(if let Some(e)=message.get("error"){Err(e.clone())}else{Ok(message["result"].clone())});}}}});
        let shutdown=stream.try_clone().unwrap();
        let conn=Arc::new(Conn{write:Mutex::new(stream),shutdown,next_id:AtomicU64::new(1),waiters,path:PathBuf::from(path),alive:Arc::new(AtomicBool::new(true))});
        send(&conn,"system.hello",&hello_params()).unwrap();
        let mut map=HashMap::new();map.insert(LOCAL_ID.to_string(),conn);
        Self{conns:Arc::new(Mutex::new(map))}
    }
    /// Always the LOCAL Agent: the desktop owns the PTY, so a terminal on
    /// another machine would be a shell this process cannot host. Asking the
    /// active machine instead would open a session on a host whose output
    /// this window has no way to read.
    pub(crate) fn terminal_rpc(&self, params: Value) -> Result<Value,String> {
        let conn=self.get(LOCAL_ID).ok_or("Connect to the Agent first")?;
        send(&conn,"terminal.session",&params).map_err(|e|e["message"].as_str().unwrap_or("Terminal authorization failed").to_owned())
    }
}
fn hello_params() -> Value {
    json!({
        "client": "symbiot-app",
        "actor": "human:local-app",
        "client_version": env!("CARGO_PKG_VERSION"),
        "protocol": "1.0",
        "features": ["subscriptions"],
    })
}

/// One JSON-RPC call, off the UI thread. Errors preserve the Agent code.
#[tauri::command]
pub async fn agent_rpc(
    state: State<'_, AgentState>,
    machine: Option<String>,
    method: String,
    params: Option<Value>,
) -> Result<Value, Value> {
    let machine = machine.unwrap_or_else(|| LOCAL_ID.to_string());
    let conn = state.get(&machine).ok_or_else(|| {
        rpc_error(
            "NOT_CONNECTED",
            format!("not connected to \"{machine}\""),
        )
    })?;
    tauri::async_runtime::spawn_blocking(move || {
        send(&conn, &method, &params.unwrap_or_else(|| json!({})))
    })
    .await
    .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?
}

/// Which socket a machine is on, or nothing. For the status line.
#[tauri::command]
pub fn agent_socket(state: State<'_, AgentState>, machine: Option<String>) -> Option<String> {
    state
        .get(&machine.unwrap_or_else(|| LOCAL_ID.to_string()))
        .map(|c| c.path.display().to_string())
}

/// Drop one machine's connection.
///
/// Dropping the socket is what frees that Agent's subscriptions, so removing
/// a machine from the App must come through here rather than by forgetting
/// it: a forgotten connection keeps the far Agent producing batches for a
/// window that stopped listening.
#[tauri::command]
pub fn agent_disconnect(state: State<'_, AgentState>, machine: String) -> bool {
    let Some(conn) = state.conns.lock().expect("conns").remove(&machine) else {
        return false;
    };
    conn.alive.store(false, Ordering::Relaxed);
    // Shutting the socket is what ends the reader thread and frees the
    // Agent's subscriptions for this connection.
    let _ = conn.shutdown.shutdown(std::net::Shutdown::Both);
    true
}

/// The machines this window holds a live connection to.
#[tauri::command]
pub fn agent_connected(state: State<'_, AgentState>) -> Vec<String> {
    state
        .conns
        .lock()
        .expect("conns")
        .iter()
        .filter(|(_, c)| c.alive.load(Ordering::Relaxed))
        .map(|(id, _)| id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dev_socket_is_tried_last() {
        // A packaged install must not silently prefer a socket in /tmp that
        // any user on the machine could have created first.
        let c = candidates();
        assert_eq!(
            c.last().unwrap(),
            &PathBuf::from("/tmp/symbiot-gpt/symbiotd.sock")
        );
        assert!(c.contains(&PathBuf::from("/run/symbiot/symbiotd.sock")));
    }

    #[test]
    #[cfg(debug_assertions)]
    fn debug_build_prefers_the_gpt_agent_before_a_system_agent() {
        let c=candidates();
        let own=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.local/state/symbiotd.sock");
        assert!(c.iter().position(|p|p==&own).unwrap()<c.iter().position(|p|p==&PathBuf::from("/run/symbiot/symbiotd.sock")).unwrap());
        if let Ok(explicit)=std::env::var("SYMBIOT_SOCKET") {assert_eq!(c[0],PathBuf::from(explicit));}
    }

    #[test]
    fn hello_identifies_the_local_human() {
        // Identify the local desktop user. Confirmation remains a separate RPC
        // reached only after the UI has collected explicit consent.
        let p = hello_params();
        assert_eq!(p["actor"], "human:local-app");
        assert_eq!(p["protocol"], "1.0");
    }
    /// Build a connected `Conn` over a socket pair, with a thread answering
    /// as the far Agent would.
    #[cfg(test)]
    fn paired_conn(reply: Value) -> (Arc<Conn>, std::thread::JoinHandle<()>) {
        let (client, server) = UnixStream::pair().unwrap();
        let read = client.try_clone().unwrap();
        let shutdown = client.try_clone().unwrap();
        let waiters: Waiters = Arc::new(Mutex::new(HashMap::new()));
        let replies = waiters.clone();
        let conn = Arc::new(Conn {
            write: Mutex::new(client),
            shutdown,
            next_id: AtomicU64::new(1),
            waiters,
            path: PathBuf::from("test"),
            alive: Arc::new(AtomicBool::new(true)),
        });
        let far = std::thread::spawn(move || {
            let mut writer = server.try_clone().unwrap();
            for line in BufReader::new(server).lines() {
                let Ok(line) = line else { break };
                let msg: Value = serde_json::from_str(&line).unwrap();
                let _ = writeln!(writer, "{}", json!({"id": msg["id"], "result": reply}));
            }
        });
        let w = conn.waiters.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(read).lines() {
                let Ok(line) = line else { break };
                let msg: Value = serde_json::from_str(&line).unwrap();
                if let Some(tx) = w.lock().unwrap().remove(&msg["id"].as_u64().unwrap()) {
                    let _ = tx.send(Ok(msg["result"].clone()));
                }
            }
        });
        (conn, far)
    }

    #[test]
    fn two_machines_answer_independently() {
        // The whole point of keying by machine: a call to the VPS must not be
        // answered by the laptop. One shared socket would make the fleet a
        // lie that looks like a feature.
        let state = AgentState::default();
        let (a, _ta) = paired_conn(json!("laptop"));
        let (b, _tb) = paired_conn(json!("vps"));
        state.conns.lock().unwrap().insert(LOCAL_ID.into(), a);
        state.conns.lock().unwrap().insert("vps".into(), b);

        let local = state.get(LOCAL_ID).unwrap();
        let vps = state.get("vps").unwrap();
        assert_eq!(send(&local, "system.status", &json!({})).unwrap(), json!("laptop"));
        assert_eq!(send(&vps, "system.status", &json!({})).unwrap(), json!("vps"));
    }

    #[test]
    fn an_unknown_machine_is_not_connected_rather_than_the_local_one() {
        // Falling back to the local Agent would show this machine's data
        // under another machine's name.
        let state = AgentState::default();
        assert!(state.get("vps").is_none());
    }

    #[test]
    fn disconnecting_one_machine_leaves_the_other_alive() {
        let state = AgentState::default();
        let (a, _ta) = paired_conn(json!("laptop"));
        let (b, _tb) = paired_conn(json!("vps"));
        state.conns.lock().unwrap().insert(LOCAL_ID.into(), a);
        state.conns.lock().unwrap().insert("vps".into(), b.clone());

        let gone = state.conns.lock().unwrap().remove("vps").unwrap();
        gone.alive.store(false, Ordering::Relaxed);
        let _ = gone.shutdown.shutdown(std::net::Shutdown::Both);

        assert!(state.get("vps").is_none());
        let local = state.get(LOCAL_ID).unwrap();
        assert_eq!(send(&local, "system.status", &json!({})).unwrap(), json!("laptop"));
        // And the closed one really is closed, not merely forgotten: the far
        // Agent frees its subscriptions when the socket goes, not when the
        // App stops reading.
        assert!(send(&b, "system.status", &json!({})).is_err());
    }

    #[test]
    fn concurrent_rpc_frames_remain_whole() {
        let (client, server) = UnixStream::pair().unwrap();
        let read = client.try_clone().unwrap();
        let waiters: Waiters = Arc::new(Mutex::new(HashMap::new()));
        let replies = waiters.clone();
        let shutdown = client.try_clone().unwrap();
        let conn = Arc::new(Conn {
            write: Mutex::new(client),
            shutdown,
            next_id: AtomicU64::new(1),
            waiters,
            path: PathBuf::from("test"),
            alive: Arc::new(AtomicBool::new(true)),
        });
        let server_thread = std::thread::spawn(move || {
            let mut writer = server.try_clone().unwrap();
            for line in BufReader::new(server).lines().take(16) {
                let message: Value =
                    serde_json::from_str(&line.unwrap()).expect("a whole RPC frame");
                assert_eq!(message["params"]["payload"].as_str().unwrap().len(), 65536);
                writeln!(writer, "{}", json!({"id":message["id"],"result":true})).unwrap();
            }
        });
        let reply_thread = std::thread::spawn(move || {
            for line in BufReader::new(read).lines().take(16) {
                let message: Value = serde_json::from_str(&line.unwrap()).unwrap();
                let sender = replies
                    .lock()
                    .unwrap()
                    .remove(&message["id"].as_u64().unwrap())
                    .unwrap();
                sender.send(Ok(message["result"].clone())).unwrap();
            }
        });
        let workers: Vec<_> = (0..16)
            .map(|_| {
                let conn = conn.clone();
                std::thread::spawn(move || {
                    assert_eq!(
                        send(&conn, "test", &json!({"payload":"x".repeat(65536)})).unwrap(),
                        json!(true)
                    );
                })
            })
            .collect();
        for worker in workers {
            worker.join().unwrap();
        }
        server_thread.join().unwrap();
        reply_thread.join().unwrap();
    }
}
