//! Native Agent transport over newline-delimited JSON-RPC on a Unix socket.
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
/// The dev socket is LAST: a developer running `symbiotd --dev` wants it, and
/// a packaged install must not silently prefer a socket in /tmp that anyone
/// on the machine could have created.
fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("SYMBIOT_SOCKET") {
        out.push(PathBuf::from(p));
    }
    out.push(PathBuf::from("/run/symbiot/symbiotd.sock"));
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        out.push(PathBuf::from(dir).join("symbiot/symbiotd.sock"));
    }
    out.push(PathBuf::from("/tmp/symbiot-gpt/symbiotd.sock"));
    out
}

type Waiters = Arc<Mutex<HashMap<u64, Sender<Result<Value, Value>>>>>;

struct Conn {
    write: Mutex<UnixStream>,
    next_id: AtomicU64,
    waiters: Waiters,
    path: PathBuf,
    alive: Arc<AtomicBool>,
}

#[derive(Default, Clone)]
pub struct AgentState {
    conn: Arc<Mutex<Option<Arc<Conn>>>>,
}

fn rpc_error(code: &str, message: String) -> Value {
    json!({ "code": code, "message": message })
}

/// Read lines forever, handing each one to its waiter or to the window.
///
/// `events.push` has no id: it is the Agent's own notification, and it goes
/// to the webview as an event rather than being queued, so a subscription is
/// live rather than polled.
fn pump<R: Runtime>(app: AppHandle<R>, read: UnixStream, waiters: Waiters, alive: Arc<AtomicBool>) {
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
            let _ = app.emit("symbiot://push", msg.get("params").cloned());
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
    let _ = app.emit("symbiot://closed", ());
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
    socket: Option<String>,
) -> Result<Value, Value> {
    let owned = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || connect_sync(app, &owned, socket))
        .await
        .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?
}

fn connect_sync<R: Runtime>(
    app: AppHandle<R>,
    state: &AgentState,
    socket: Option<String>,
) -> Result<Value, Value> {
    let mut guard = state.conn.lock().expect("conn");
    if let Some(existing) = guard.as_ref().filter(|c| c.alive.load(Ordering::Relaxed)) {
        // Already connected: say hello again rather than opening a second
        // socket. Two connections would mean two subscription sets, and the
        // Agent frees a connection's subscriptions when it drops.
        return send(existing, "system.hello", &hello_params());
    }

    let paths: Vec<PathBuf> = match socket {
        Some(p) => vec![PathBuf::from(p)],
        None => candidates(),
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
                let conn = Conn {
                    write: Mutex::new(stream),
                    next_id: AtomicU64::new(1),
                    waiters: Arc::clone(&waiters),
                    path: path.clone(),
                    alive: alive.clone(),
                };
                let handle = app.clone();
                std::thread::spawn(move || pump(handle, read, waiters, alive));
                let hello = send(&conn, "system.hello", &hello_params())?;
                *guard = Some(Arc::new(conn));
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
    method: String,
    params: Option<Value>,
) -> Result<Value, Value> {
    let conn = state
        .conn
        .lock()
        .expect("conn")
        .as_ref()
        .cloned()
        .ok_or_else(|| rpc_error("NOT_CONNECTED", "connect to an Agent first".into()))?;
    tauri::async_runtime::spawn_blocking(move || {
        send(&conn, &method, &params.unwrap_or_else(|| json!({})))
    })
    .await
    .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?
}

/// Which socket the window is on, or nothing. For the status line.
#[tauri::command]
pub fn agent_socket(state: State<'_, AgentState>) -> Option<String> {
    state
        .conn
        .lock()
        .expect("conn")
        .as_ref()
        .map(|c| c.path.display().to_string())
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
    fn hello_identifies_the_local_human() {
        // Identify the local desktop user. Confirmation remains a separate RPC
        // reached only after the UI has collected explicit consent.
        let p = hello_params();
        assert_eq!(p["actor"], "human:local-app");
        assert_eq!(p["protocol"], "1.0");
    }
    #[test]
    fn concurrent_rpc_frames_remain_whole() {
        let (client, server) = UnixStream::pair().unwrap();
        let read = client.try_clone().unwrap();
        let waiters: Waiters = Arc::new(Mutex::new(HashMap::new()));
        let replies = waiters.clone();
        let conn = Arc::new(Conn {
            write: Mutex::new(client),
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
