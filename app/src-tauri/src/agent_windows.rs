//! Windows desktop JSON-RPC transport. Local Agents use a named pipe; remote
//! Agents use the fixed SSH stdio relay with strict host-key verification.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Runtime, State};

const PIPE: &str = r"\\.\pipe\SymbiotAgent";
const CALL_TIMEOUT: Duration = Duration::from_secs(30);
type Waiters = Arc<Mutex<HashMap<u64, Sender<Result<Value, Value>>>>>;

struct Conn {
    writer: Mutex<Option<Box<dyn Write + Send>>>,
    local: Mutex<Option<tokio::io::BufReader<tokio::net::windows::named_pipe::NamedPipeClient>>>,
    child: Mutex<Option<Child>>,
    next_id: AtomicU64,
    waiters: Waiters,
    alive: Arc<AtomicBool>,
    connection_id: String,
    target: Option<crate::ssh::SshTarget>,
    address: String,
}

#[derive(Default, Clone)]
pub struct AgentState {
    foreground: Arc<Mutex<Option<Arc<Conn>>>>,
    background: Arc<Mutex<HashMap<String, Arc<Conn>>>>,
    transition: Arc<Mutex<()>>,
}

fn error(code: &str, message: impl Into<String>) -> Value {
    let unknown = matches!(code, "TIMEOUT" | "TRANSPORT");
    json!({"code":code,"message":message.into(),"data":{
        "code":code,"outcome":if unknown {"unknown"}else{"not_admitted"},
        "retryable":false,"retry":if unknown {"inspect_state"}else{"never"}
    }})
}

fn hello_params(remote: bool) -> Value {
    json!({"client":"symbiot-app","actor":if remote {"human:ssh-app"} else {"human:local-app"},
        "client_version":env!("CARGO_PKG_VERSION"),"protocol":"1.0","features":["subscriptions"]})
}

fn pump<R: Runtime>(
    app: AppHandle<R>,
    reader: impl Read,
    waiters: Waiters,
    alive: Arc<AtomicBool>,
    connection_id: String,
) {
    let mut reader = BufReader::new(reader);
    loop {
        let mut line = String::new();
        let Ok(n) = reader
            .by_ref()
            .take(4 * 1024 * 1024 + 1)
            .read_line(&mut line)
        else {
            break;
        };
        if n == 0 || n > 4 * 1024 * 1024 {
            break;
        }
        let Ok(msg) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if let Some(id) = msg.get("id").and_then(Value::as_u64) {
            if let Some(tx) = waiters.lock().expect("waiters").remove(&id) {
                let reply = match msg.get("error") {
                    Some(e) if !e.is_null() => Err(e.clone()),
                    _ => Ok(msg.get("result").cloned().unwrap_or(Value::Null)),
                };
                let _ = tx.send(reply);
            }
        } else {
            let topic = match msg.get("method").and_then(Value::as_str) {
                Some("events.push") => Some("symbiot://push"),
                Some("system.push") => Some("symbiot://status"),
                _ => None,
            };
            if let (Some(topic), Some(mut params)) =
                (topic, msg.get("params").filter(|p| p.is_object()).cloned())
            {
                params["connection_id"] = json!(connection_id);
                let _ = app.emit(topic, params);
            }
        }
    }
    alive.store(false, Ordering::Relaxed);
    for (_, tx) in waiters.lock().expect("waiters").drain() {
        let _ = tx.send(Err(error("TRANSPORT", "The Agent closed the connection.")));
    }
    let _ = app.emit("symbiot://closed", json!({"connection_id":connection_id}));
}

fn send(conn: &Conn, method: &str, params: Value) -> Result<Value, Value> {
    let id = conn.next_id.fetch_add(1, Ordering::Relaxed);
    let line = json!({"jsonrpc":"2.0","id":id,"method":method,"params":params}).to_string() + "\n";
    if conn.target.is_none() {
        return send_local(conn, id, &line);
    }
    let (tx, rx) = channel();
    conn.waiters.lock().expect("waiters").insert(id, tx);
    let mut guard = conn.writer.lock().expect("writer");
    let writer = guard.as_mut().expect("SSH writer");
    if let Err(e) = writer
        .write_all(line.as_bytes())
        .and_then(|_| writer.flush())
    {
        conn.waiters.lock().expect("waiters").remove(&id);
        return Err(error("TRANSPORT", e.to_string()));
    }

    drop(guard);
    match rx.recv_timeout(CALL_TIMEOUT) {
        Ok(value) => value,
        Err(_) => {
            conn.waiters.lock().expect("waiters").remove(&id);
            Err(error("TIMEOUT", "No answer from the Agent in 30 seconds."))
        }
    }
}

fn send_local(conn: &Conn, id: u64, request: &str) -> Result<Value, Value> {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt};

    const MAX_FRAME: usize = 4 * 1024 * 1024;
    let mut local = conn.local.lock().expect("local pipe");
    let pipe = local
        .as_mut()
        .ok_or_else(|| error("STALE_CONNECTION", "The Agent pipe is closed."))?;
    // Local v1 monitoring uses request/reply. Do not issue a blocking read before
    // sending the request on another handle to the same synchronous Windows pipe.
    let result = tauri::async_runtime::block_on(async {
        tokio::time::timeout(CALL_TIMEOUT, async {
            pipe.get_mut().write_all(request.as_bytes()).await?;
            let mut line = String::new();
            let count = (&mut *pipe)
                .take((MAX_FRAME + 1) as u64)
                .read_line(&mut line)
                .await?;
            if count == 0 || count > MAX_FRAME || !line.ends_with('\n') {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Incomplete Agent response",
                ));
            }
            let reply: Value = serde_json::from_str(&line)?;
            if reply.get("id").and_then(Value::as_u64) != Some(id) {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Unexpected Agent response ID",
                ));
            }
            Ok::<_, std::io::Error>(reply)
        })
        .await
    });
    match result {
        Ok(Ok(reply)) => match reply.get("error").filter(|value| !value.is_null()) {
            Some(value) => Err(value.clone()),
            None => Ok(reply.get("result").cloned().unwrap_or(Value::Null)),
        },
        failure => {
            local.take();
            conn.alive.store(false, Ordering::Relaxed);
            match failure {
                Ok(Err(err)) => Err(error("TRANSPORT", err.to_string())),
                _ => Err(error("TIMEOUT", "No answer from the Agent in 30 seconds.")),
            }
        }
    }
}

impl Conn {
    fn close(&self) {
        self.alive.store(false, Ordering::Relaxed);
        self.local.lock().expect("local pipe").take();
        if let Some(mut child) = self.child.lock().expect("child").take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        for (_, tx) in self.waiters.lock().expect("waiters").drain() {
            let _ = tx.send(Err(error(
                "STALE_CONNECTION",
                "The selected machine changed.",
            )));
        }
    }
}

impl Drop for Conn {
    fn drop(&mut self) {
        self.close();
    }
}

fn open_remote(
    target: &crate::ssh::SshTarget,
) -> Result<
    (
        Box<dyn Read + Send>,
        Box<dyn Write + Send>,
        Option<Child>,
        String,
    ),
    Value,
> {
    target.validate().map_err(|e| error("INVALID_ARGS", e))?;
    let mut child = Command::new("ssh")
        .args(target.args(target.relay_command()))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| error("SSH", format!("Could not start OpenSSH: {e}")))?;
    let stdout = child.stdout.take().expect("piped stdout");
    let stdin = child.stdin.take().expect("piped stdin");
    let mut stderr = child.stderr.take().expect("piped stderr");
    let diagnostics = Arc::new(Mutex::new(Vec::new()));
    let diagnostic_sink = diagnostics.clone();
    std::thread::spawn(move || {
        let mut chunk = [0u8; 1024];
        while let Ok(n) = stderr.read(&mut chunk) {
            if n == 0 {
                break;
            }
            let mut output = diagnostic_sink.lock().expect("SSH diagnostics");
            let remaining = 4096usize.saturating_sub(output.len());
            output.extend_from_slice(&chunk[..n.min(remaining)]);
        }
    });
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let result = reader.by_ref().take(256).read_line(&mut line);
        let _ = tx.send((result, line, reader));
    });
    match rx.recv_timeout(Duration::from_secs(20)) {
        Ok((Ok(_), line, reader)) if line == "SYMBIOT_RELAY_READY\n" => Ok((
            Box::new(reader),
            Box::new(stdin),
            Some(child),
            target.label(),
        )),
        _ => {
            let _ = child.kill();
            let _ = child.wait();
            let details = String::from_utf8_lossy(&diagnostics.lock().expect("SSH diagnostics"))
                .chars()
                .filter(|c| !c.is_control() || *c == '\n')
                .collect::<String>();
            Err(error("SSH", format!("The Agent relay did not start. Verify its host fingerprint, SSH key, relay installation and account permissions. {details}")))
        }
    }
}

fn open_local(
    socket: Option<String>,
) -> Result<tokio::io::BufReader<tokio::net::windows::named_pipe::NamedPipeClient>, Value> {
    if socket.as_deref().is_some_and(|s| s != PIPE) {
        return Err(error(
            "INVALID_ARGS",
            "This Windows desktop connects to the fixed local Agent pipe.",
        ));
    }
    tauri::async_runtime::block_on(async {
        tokio::net::windows::named_pipe::ClientOptions::new()
            .open(PIPE)
            .map(tokio::io::BufReader::new)
            .map_err(|e| {
                error(
                    "NOT_FOUND",
                    format!("Could not open the Windows Agent pipe: {e}"),
                )
            })
    })
}

fn decorate(hello: &mut Value, conn: &Conn) {
    let remote = conn.target.is_some();
    hello["connection"] = json!({"id":conn.connection_id,
        "kind":if remote {"ssh"} else {"local"},"address":conn.address,
        "host_key_verification":if remote {"strict_openssh_verified"} else {"not_applicable"},
        "verification_detail":if remote {"OpenSSH StrictHostKeyChecking=yes completed successfully; key fingerprint is not exposed."}
            else {"Local Windows named pipe; SSH host-key verification does not apply."}});
}

#[tauri::command]
pub async fn agent_connect<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AgentState>,
    socket: Option<String>,
    ssh: Option<crate::ssh::SshTarget>,
    background: Option<bool>,
) -> Result<Value, Value> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if socket.is_some() && ssh.is_some() {
            return Err(error("INVALID_ARGS", "Choose a local pipe or SSH."));
        }
        let background = background.unwrap_or(false);
        let _transition = if background {
            None
        } else {
            Some(state.transition.lock().expect("transition"))
        };
        let (reader, writer, child, address, local) = match &ssh {
            Some(target) => {
                let (reader, writer, child, address) = open_remote(target)?;
                (Some(reader), Some(writer), child, address, None)
            }
            None => (None, None, None, PIPE.into(), Some(open_local(socket)?)),
        };
        static GENERATION: AtomicU64 = AtomicU64::new(1);
        let conn = Arc::new(Conn {
            writer: Mutex::new(writer),
            local: Mutex::new(local),
            child: Mutex::new(child),
            next_id: AtomicU64::new(1),
            waiters: Arc::new(Mutex::new(HashMap::new())),
            alive: Arc::new(AtomicBool::new(true)),
            connection_id: format!(
                "{}-{}",
                std::process::id(),
                GENERATION.fetch_add(1, Ordering::Relaxed)
            ),
            target: ssh,
            address,
        });
        let handle = app.clone();
        let waiters = conn.waiters.clone();
        let alive = conn.alive.clone();
        let id = conn.connection_id.clone();
        if let Some(reader) = reader {
            std::thread::spawn(move || pump(handle, reader, waiters, alive, id));
        }
        let mut hello = match send(&conn, "system.hello", hello_params(conn.target.is_some())) {
            Ok(hello) => hello,
            Err(error) => {
                conn.close();
                return Err(error);
            }
        };
        if let Some(target) = &conn.target {
            let actual = hello
                .pointer("/agent/platform")
                .and_then(Value::as_str)
                .unwrap_or("linux");
            if actual != target.platform_name() {
                conn.close();
                return Err(error(
                    "PLATFORM_MISMATCH",
                    format!(
                        "This saved computer is {}, but the Agent reports {actual}.",
                        target.platform_name()
                    ),
                ));
            }
        } else if hello.pointer("/agent/platform").and_then(Value::as_str) != Some("windows") {
            conn.close();
            return Err(error(
                "PLATFORM_MISMATCH",
                "The local pipe did not identify a Windows Agent.",
            ));
        }
        decorate(&mut hello, &conn);
        if background {
            state
                .background
                .lock()
                .expect("background")
                .insert(conn.connection_id.clone(), conn);
        } else if let Some(old) = state.foreground.lock().expect("foreground").replace(conn) {
            old.close();
        }
        Ok(hello)
    })
    .await
    .map_err(|e| error("TRANSPORT", e.to_string()))?
}

#[tauri::command]
pub async fn agent_rpc(
    state: State<'_, AgentState>,
    method: String,
    params: Option<Value>,
    connection_id: Option<String>,
) -> Result<Value, Value> {
    let id = connection_id
        .ok_or_else(|| error("STALE_CONNECTION", "No Agent connection was selected."))?;
    let conn = state
        .foreground
        .lock()
        .expect("foreground")
        .as_ref()
        .filter(|c| c.connection_id == id)
        .cloned()
        .or_else(|| {
            state
                .background
                .lock()
                .expect("background")
                .get(&id)
                .cloned()
        })
        .ok_or_else(|| {
            error(
                "STALE_CONNECTION",
                "The requested Agent connection is closed.",
            )
        })?;
    if !conn.alive.load(Ordering::Relaxed) {
        return Err(error("STALE_CONNECTION", "The Agent disconnected."));
    }
    let params = params.unwrap_or_else(|| json!({}));
    if conn.target.is_some()
        && (method.starts_with("terminal.") || params["tool"] == "terminal.run")
    {
        return Err(error(
            "LOCAL_TERMINAL_ONLY",
            "Remote terminal access is unavailable in the Windows monitoring desktop.",
        ));
    }
    tauri::async_runtime::spawn_blocking(move || send(&conn, &method, params))
        .await
        .map_err(|e| error("TRANSPORT", e.to_string()))?
}

#[tauri::command]
pub fn agent_disconnect(state: State<'_, AgentState>, connection_id: String) {
    let _transition = state.transition.lock().expect("transition");
    let mut foreground = state.foreground.lock().expect("foreground");
    if foreground
        .as_ref()
        .is_some_and(|c| c.connection_id == connection_id)
    {
        if let Some(conn) = foreground.take() {
            conn.close();
        }
    } else if let Some(conn) = state
        .background
        .lock()
        .expect("background")
        .remove(&connection_id)
    {
        conn.close();
    }
}

#[tauri::command]
pub fn agent_socket(state: State<'_, AgentState>) -> Option<String> {
    state
        .foreground
        .lock()
        .expect("foreground")
        .as_ref()
        .map(|c| c.address.clone())
}
