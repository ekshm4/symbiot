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
    out.push(PathBuf::from("/run/symbiot-gpt/symbiotd.sock"));
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        out.push(PathBuf::from(dir).join("symbiot-gpt/symbiotd.sock"));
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
    connection_id: String,
    target: Option<crate::ssh::SshTarget>,
    tunnel: Mutex<Option<crate::ssh::Tunnel>>,
}

#[derive(Default, Clone)]
pub struct AgentState {
    conn: Arc<Mutex<Option<Arc<Conn>>>>,
    background: Arc<Mutex<HashMap<String, Arc<Conn>>>>,
    transition: Arc<Mutex<()>>,
}

fn rpc_error(code: &str, message: String) -> Value {
    // Keep the native command's string code while carrying the same safe
    // outcome contract as Agent JSON-RPC errors.
    let unknown = matches!(code, "TIMEOUT" | "TRANSPORT");
    json!({
        "code": code,
        "message": message,
        "data": {
            "code": code,
            "outcome": if unknown { "unknown" } else { "not_admitted" },
            "retryable": false,
            "retry": if unknown { "inspect_state" } else { "never" }
        }
    })
}

/// Read lines forever, handing each one to its waiter or to the window.
///
/// `events.push` has no id: it is the Agent's own notification, and it goes
/// to the webview as an event rather than being queued, so a subscription is
/// live rather than polled.
fn pump<R: Runtime>(app: AppHandle<R>, read: UnixStream, waiters: Waiters, alive: Arc<AtomicBool>, connection_id:String) {
    let mut reader = BufReader::new(read);
    loop {
        let mut line=String::new();
        use std::io::Read as _;
        let Ok(n)=reader.by_ref().take(4*1024*1024+1).read_line(&mut line) else {break};
        if n==0||n>4*1024*1024{break}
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
        let topic=match msg.get("method").and_then(Value::as_str){Some("events.push")=>Some("symbiot://push"),Some("system.push")=>Some("symbiot://status"),_=>None};
        if let Some(topic)=topic {
            let Some(mut params)=msg.get("params").filter(|p|p.is_object()).cloned() else {continue};
            params["connection_id"]=json!(connection_id);
            let _ = app.emit(topic, params);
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
    let _ = app.emit("symbiot://closed", json!({"connection_id":connection_id}));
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

/// Connect to this PC or explicitly selected SSH host. Each frontend client
/// receives a connection ID; stale requests can never follow a machine switch.
#[tauri::command]
pub async fn agent_connect<R: Runtime>(app:AppHandle<R>,state:State<'_,AgentState>,terminal:State<'_,crate::terminal::TerminalState>,remote_coding:State<'_,crate::remote_coding::RemoteCodingState>,remote_shell:State<'_,crate::remote_shell::RemoteShellState>,socket:Option<String>,ssh:Option<crate::ssh::SshTarget>,background:Option<bool>)->Result<Value,Value>{
 let owned=state.inner().clone();let terminal=terminal.inner().clone();let remote_coding=remote_coding.inner().clone();let remote_shell=remote_shell.inner().clone();
 tauri::async_runtime::spawn_blocking(move||connect_sync(app,&owned,&terminal,&remote_coding,&remote_shell,socket,ssh,background.unwrap_or(false))).await.map_err(|e|rpc_error("TRANSPORT",e.to_string()))?
}

fn connect_sync<R:Runtime>(app:AppHandle<R>,state:&AgentState,terminal:&crate::terminal::TerminalState,remote_coding:&crate::remote_coding::RemoteCodingState,remote_shell:&crate::remote_shell::RemoteShellState,socket:Option<String>,ssh:Option<crate::ssh::SshTarget>,background:bool)->Result<Value,Value>{
 if ssh.is_some()&&socket.is_some(){return Err(rpc_error("INVALID_ARGS","Choose a local socket or SSH, not both".into()))}
 if let Some(target)=&ssh{target.validate().map_err(|e|rpc_error("INVALID_ARGS",e))?;}
 let _transition=if background {None}else{Some(state.lock_transition().map_err(|e|rpc_error("TRANSPORT",e))?)};
 if !background {
  let guard=state.conn.lock().expect("conn");
  if let Some(existing)=guard.as_ref().filter(|c|c.alive.load(Ordering::Relaxed)&&c.target==ssh&&(socket.is_none()||socket.as_ref().is_some_and(|p|std::path::Path::new(p)==c.path))){
   let mut hello=send(existing,"system.hello",&hello_for(existing))?;decorate(&mut hello,existing);return Ok(hello)
  }
 }
 if !background {terminal.prepare_agent_switch().map_err(|e|rpc_error("TERMINAL_ACTIVE",e))?;}
 if !background {remote_shell.close();remote_coding.close();}
 let mut guard=if background {None}else{Some(state.conn.lock().expect("conn"))};
 let tunnel=ssh.as_ref().map(crate::ssh::Tunnel::start).transpose().map_err(|e|rpc_error("SSH",e))?;
 let paths=if let Some(t)=&tunnel{vec![t.socket.clone()]}else if let Some(p)=socket{vec![PathBuf::from(p)]}else{candidates()};
 let mut last=String::new();
 for path in paths{
  match UnixStream::connect(&path){Ok(stream)=>{
   stream.set_write_timeout(Some(CALL_TIMEOUT)).map_err(|e|rpc_error("TRANSPORT",e.to_string()))?;
   let read=stream.try_clone().map_err(|e|rpc_error("TRANSPORT",e.to_string()))?;
   let waiters:Waiters=Arc::new(Mutex::new(HashMap::new()));let alive=Arc::new(AtomicBool::new(true));
   static GENERATION:AtomicU64=AtomicU64::new(1);
   let conn=Arc::new(Conn{write:Mutex::new(stream),next_id:AtomicU64::new(1),waiters:waiters.clone(),path,alive:alive.clone(),connection_id:format!("{}-{}",std::process::id(),GENERATION.fetch_add(1,Ordering::Relaxed)),target:ssh,tunnel:Mutex::new(tunnel)});
   let handle=app.clone();let generation=conn.connection_id.clone();std::thread::spawn(move||pump(handle,read,waiters,alive,generation));
   let mut hello=send(&conn,"system.hello",&hello_for(&conn)).map_err(|e|{
    if let Some(tunnel)=conn.tunnel.lock().ok().and_then(|t|t.as_ref().map(|v|v.diagnostics())){rpc_error("SSH",format!("SSH could not reach the remote Agent. Check that symbiot-gpt-agent is running, the SSH account belongs to symbiot-gpt, and the installed Agent relay command is allowed. {tunnel}"))}else{e}
   })?;
   if let Some(target)=conn.target.as_ref(){
    // Older Linux Agents omit platform. An explicit Windows target must identify
    // itself; a saved OS never silently follows a different Agent after reuse.
    let actual=hello.pointer("/agent/platform").and_then(Value::as_str).unwrap_or("linux");
    if actual!=target.platform_name(){return Err(rpc_error("PLATFORM_MISMATCH",format!("This saved computer is {}, but the Agent reports {actual}. Check its operating system in Settings.",target.platform_name())))}
   }
   decorate(&mut hello,&conn);
   if background { state.background.lock().expect("background connections").insert(conn.connection_id.clone(),conn); }
   else { if let Some(old)=guard.as_mut().expect("foreground guard").replace(conn){old.close();} }
   return Ok(hello)
  },Err(e)=>last=format!("{}: {e}",path.display())}
 }
 Err(rpc_error("NOT_FOUND",format!("No Agent socket could be opened ({last})")))
}
fn decorate(hello:&mut Value,conn:&Conn){let remote=conn.target.is_some();hello["connection"]=json!({"id":conn.connection_id,"kind":if remote{"ssh"}else{"local"},"address":conn.target.as_ref().map(|t|t.label()).unwrap_or_else(||"This PC".into()),"host_key_verification":if remote{"strict_openssh_verified"}else{"not_applicable"},"verification_detail":if remote{"OpenSSH StrictHostKeyChecking=yes completed successfully; key fingerprint is not exposed."}else{"Local Unix socket; SSH host-key verification does not apply."}});}
impl Conn{
 fn close(&self){self.alive.store(false,Ordering::Relaxed);let _=self.write.lock().map(|s|s.shutdown(std::net::Shutdown::Both));self.tunnel.lock().ok().and_then(|mut t|t.take());for(_,tx)in self.waiters.lock().expect("waiters").drain(){let _=tx.send(Err(rpc_error("STALE_CONNECTION","The selected machine changed. Review the request on the intended machine.".into())));}}
}
impl Drop for Conn{fn drop(&mut self){self.close();}}

impl AgentState {
    /// A coding request must name the connection generation that the UI saw.
    /// Never accept a host or user supplied by the model or webview here.
    pub(crate) fn coding_target(&self, connection_id: &str) -> Result<crate::ssh::SshTarget, String> {
        let guard = self.conn.lock().map_err(|e| e.to_string())?;
        let conn = guard.as_ref().ok_or("Connect to a remote machine first.")?;
        if !conn.alive.load(Ordering::Relaxed) || conn.connection_id != connection_id {
            return Err("The selected machine changed. Open its coding workspace again.".into());
        }
        conn.target.clone().ok_or("This is a local connection; use the local coding service.".into())
    }
    /// The interactive SSH shell uses the selected Agent's native terminal
    /// audit session. Generic webview RPC remains unable to send terminal.*
    /// to a remote Agent.
    pub(crate) fn remote_shell_audit(&self, connection_id:&str, params:Value)->Result<Value,String>{
        let conn=self.conn.lock().map_err(|e|e.to_string())?.as_ref().cloned().ok_or("Remote Agent disconnected")?;
        if conn.connection_id!=connection_id||conn.target.is_none()||!conn.alive.load(Ordering::Relaxed){return Err("Remote Agent connection changed".into())}
        send(&conn,"terminal.session",&params).map_err(|e|e["message"].as_str().unwrap_or("Remote terminal audit failed").to_owned())
    }
    fn connection_for_id(&self,id:Option<&str>)->Option<Arc<Conn>>{
        let id=id?;
        self.conn.lock().expect("conn").as_ref().filter(|c|c.connection_id==id).cloned()
            .or_else(||self.background.lock().expect("background connections").get(id).cloned())
    }
    // Serialize shell creation and machine switching before either acquires
    // the terminal/connection locks; those operations otherwise invert them.
    pub(crate) fn lock_transition(&self)->Result<std::sync::MutexGuard<'_,()>,String>{self.transition.lock().map_err(|e|e.to_string())}
    #[cfg(test)]
    pub(crate) fn terminal_test_connect(path:&str)->Self{
        let stream=UnixStream::connect(path).unwrap();let read=stream.try_clone().unwrap();let waiters:Waiters=Arc::new(Mutex::new(HashMap::new()));let replies=waiters.clone();
        std::thread::spawn(move||{for line in BufReader::new(read).lines(){let Ok(line)=line else{break};let Ok(message)=serde_json::from_str::<Value>(&line)else{continue};if let Some(id)=message["id"].as_u64(){if let Some(tx)=replies.lock().unwrap().remove(&id){let _=tx.send(if let Some(e)=message.get("error"){Err(e.clone())}else{Ok(message["result"].clone())});}}}});
        let conn=Arc::new(Conn{write:Mutex::new(stream),next_id:AtomicU64::new(1),waiters,path:PathBuf::from(path),alive:Arc::new(AtomicBool::new(true)),connection_id:"test".into(),target:None,tunnel:Mutex::new(None)});
        send(&conn,"system.hello",&hello_params()).unwrap();Self{conn:Arc::new(Mutex::new(Some(conn))),background:Arc::new(Mutex::new(HashMap::new())),transition:Arc::new(Mutex::new(()))}
    }
    pub(crate) fn pin_local(&self)->Result<Self,String>{
        let conn=self.conn.lock().map_err(|e|e.to_string())?.as_ref().cloned().ok_or("Connect to this PC first")?;
        if conn.target.is_some(){return Err("The terminal runs on this PC. Select This PC before opening a shell.".into())}
        if !conn.alive.load(Ordering::Relaxed){return Err("This PC's Agent is disconnected".into())}
  Ok(Self{conn:Arc::new(Mutex::new(Some(conn))),background:self.background.clone(),transition:self.transition.clone()})
    }
    pub(crate) fn terminal_rpc(&self, params: Value) -> Result<Value,String> {
        let conn=self.conn.lock().map_err(|e|e.to_string())?.as_ref().cloned().ok_or("Connect to the Agent first")?;
        if conn.target.is_some()||!conn.alive.load(Ordering::Relaxed){return Err("The local terminal Agent is no longer connected".into())}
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
    method: String,
    params: Option<Value>,
    connection_id: Option<String>,
) -> Result<Value, Value> {
    let conn = state.connection_for_id(connection_id.as_deref())
        .ok_or_else(|| rpc_error("STALE_CONNECTION", "The requested Agent connection is closed.".into()))?;
    validate_route(&conn,connection_id.as_deref(),&method,params.as_ref())?;
    tauri::async_runtime::spawn_blocking(move || {
        send(&conn, &method, &params.unwrap_or_else(|| json!({})))
    })
    .await
    .map_err(|e| rpc_error("TRANSPORT", e.to_string()))?
}

#[tauri::command]
pub fn agent_disconnect(state: State<'_, AgentState>, remote_coding:State<'_,crate::remote_coding::RemoteCodingState>, remote_shell:State<'_,crate::remote_shell::RemoteShellState>, connection_id: String) {
    let _transition=state.lock_transition().expect("transition");
    let foreground_match=state.conn.lock().expect("conn").as_ref().is_some_and(|c|c.connection_id==connection_id);
    if foreground_match {
        remote_shell.close();
        remote_coding.close();
        let mut foreground=state.conn.lock().expect("conn");
        if let Some(conn)=foreground.take(){conn.close();}
        return;
    }
    if let Some(conn)=state.background.lock().expect("background connections").remove(&connection_id){conn.close();}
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
    fn transport_timeout_is_unknown_and_never_retryable() {
        let e = rpc_error("TIMEOUT", "no response".into());
        assert_eq!(e["code"], "TIMEOUT");
        assert_eq!(e["data"]["code"], "TIMEOUT");
        assert_eq!(e["data"]["outcome"], "unknown");
        assert_eq!(e["data"]["retryable"], false);
        assert_eq!(e["data"]["retry"], "inspect_state");
        let denied = rpc_error("NOT_CONNECTED", "offline".into());
        assert_eq!(denied["data"]["outcome"], "not_admitted");
        assert_eq!(denied["data"]["retry"], "never");
    }

    #[test]
    fn the_dev_socket_is_tried_last() {
        // A packaged install must not silently prefer a socket in /tmp that
        // any user on the machine could have created first.
        let c = candidates();
        assert_eq!(
            c.last().unwrap(),
            &PathBuf::from("/tmp/symbiot-gpt/symbiotd.sock")
        );
        assert!(c.contains(&PathBuf::from("/run/symbiot-gpt/symbiotd.sock")));
        if std::env::var("SYMBIOT_SOCKET").ok().as_deref()!=Some("/run/symbiot/symbiotd.sock"){assert!(!c.contains(&PathBuf::from("/run/symbiot/symbiotd.sock")));}
    }

    #[test]
    #[cfg(debug_assertions)]
    fn debug_build_prefers_the_gpt_agent_before_a_system_agent() {
        let c=candidates();
        let own=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.local/state/symbiotd.sock");
        assert!(c.iter().position(|p|p==&own).unwrap()<c.iter().position(|p|p==&PathBuf::from("/run/symbiot-gpt/symbiotd.sock")).unwrap());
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
    #[test]
    fn stale_ids_and_remote_terminal_requests_are_rejected_before_sending(){
        let(client,_server)=UnixStream::pair().unwrap();
        let mut conn=Conn{write:Mutex::new(client),next_id:AtomicU64::new(1),waiters:Arc::new(Mutex::new(HashMap::new())),path:PathBuf::from("test"),alive:Arc::new(AtomicBool::new(true)),connection_id:"current".into(),target:None,tunnel:Mutex::new(None)};
        assert_eq!(validate_route(&conn,Some("previous"),"actions.confirm",None).unwrap_err()["code"],"STALE_CONNECTION");
        assert!(validate_route(&conn,None,"system.status",None).is_err());
        assert!(validate_route(&conn,Some("current"),"system.status",None).is_ok());
        conn.target=Some(crate::ssh::SshTarget{host:"server".into(),user:"owner".into(),port:22,platform:crate::ssh::AgentPlatform::Linux});
        assert!(validate_route(&conn,Some("current"),"system.status",None).is_ok());
        assert_eq!(hello_for(&conn)["actor"],"human:ssh-app");
        for(method,params)in [("terminal.session",json!({})),("terminal.run",json!({"command":"id"})),("actions.plan",json!({"steps":[{"tool":"terminal.run","args":{"command":"id"}}]}))]{assert_eq!(validate_route(&conn,Some("current"),method,Some(&params)).unwrap_err()["code"],"LOCAL_TERMINAL_ONLY");}
        let state=AgentState{conn:Arc::new(Mutex::new(Some(Arc::new(conn)))),background:Arc::new(Mutex::new(HashMap::new())),transition:Arc::new(Mutex::new(()))};
        assert!(state.pin_local().is_err());
    }

    #[test]
    fn foreground_and_background_connections_route_only_by_exact_id(){
        let make=|id:&str|{
            let (stream,_peer)=UnixStream::pair().unwrap();
            Arc::new(Conn{write:Mutex::new(stream),next_id:AtomicU64::new(1),waiters:Arc::new(Mutex::new(HashMap::new())),path:PathBuf::from(id),alive:Arc::new(AtomicBool::new(true)),connection_id:id.into(),target:None,tunnel:Mutex::new(None)})
        };
        let foreground=make("foreground");let background=make("background");
        let state=AgentState{conn:Arc::new(Mutex::new(Some(foreground))),background:Arc::new(Mutex::new(HashMap::from([("background".into(),background)]))),transition:Arc::new(Mutex::new(()))};
        assert_eq!(state.connection_for_id(Some("foreground")).unwrap().connection_id,"foreground");
        assert_eq!(state.connection_for_id(Some("background")).unwrap().connection_id,"background");
        assert!(state.connection_for_id(Some("other")).is_none());
        assert!(state.connection_for_id(None).is_none());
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
            connection_id:"test".into(),target:None,tunnel:Mutex::new(None),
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

fn validate_route(conn:&Conn,id:Option<&str>,method:&str,params:Option<&Value>)->Result<(),Value>{
 if id!=Some(conn.connection_id.as_str())||!conn.alive.load(Ordering::Relaxed){return Err(rpc_error("STALE_CONNECTION","This request belongs to a different or disconnected machine".into()))}
 let p=params.cloned().unwrap_or(json!({}));
 if conn.target.is_some()&&(method.starts_with("terminal.")||p["tool"]=="terminal.run"||p["steps"].as_array().is_some_and(|steps|steps.iter().any(|s|s["tool"]=="terminal.run"))){return Err(rpc_error("LOCAL_TERMINAL_ONLY","The terminal runs on this PC. Select This PC, then run ssh normally for a remote shell.".into()))}
 Ok(())
}

fn hello_for(conn:&Conn)->Value{let mut params=hello_params();if conn.target.is_some(){params["actor"]=json!("human:ssh-app");}params}
