//! The local tool API socket server —
//! `03-agent/12-tool-api/local-socket-server`, behaviours 1, 2, 3, 4, 5 and 7.
//!
//! Protocol: `app-agent-protocol.md` v1 — newline-delimited JSON-RPC 2.0 over a
//! Unix socket, 4 MB cap, `system.hello` first.

use crate::health::Health;
use crate::registry::{validate_args, ToolRegistry};
use crate::store::EventStore;
use crate::subs::{Filter, SubscriptionSet, BATCH_MS};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const PROTOCOL: &str = "1.0";
pub const MAX_MSG: usize = 4 * 1024 * 1024;
/// Behaviour 7: up to 20 concurrent clients.
pub const MAX_CLIENTS: usize = 20;
/// Behaviour 6's local set: what a local client may declare itself to be.
/// The actor KINDS a local client may claim.
///
/// The check below compares the kind, not the whole string: an actor is
/// `human` or `human:ek`, and matching the whole string refused every
/// IDENTIFIED human — so an App that said which person was asking could not
/// connect at all, while an anonymous one could. That is backwards, and it
/// made the audit trail impossible to fill: every record would say "human",
/// which is not an audit trail. `profiles::human_only` had the identical bug
/// and was fixed; this was the same mistake one layer out.
pub const LOCAL_ACTORS: [&str; 4] = ["human", "copilot", "operator", "coding_agent"];

/// The part before the colon, which is what every rule in this Agent gates on.
pub fn actor_kind(actor: &str) -> &str {
    actor.split(':').next().unwrap_or(actor)
}

/// `SO_PEERCRED`, for behaviour 2.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Ucred {
    pub pid: i32,
    pub uid: u32,
    pub gid: u32,
}

/// Read the peer's credentials from a connected Unix socket.
pub fn peer_cred(s: &UnixStream) -> std::io::Result<Ucred> {
    // SOL_SOCKET = 1, SO_PEERCRED = 17 on Linux.
    let mut cred = Ucred::default();
    let mut len = std::mem::size_of::<Ucred>() as u32;
    let rc = unsafe {
        getsockopt(
            s.as_raw_fd(), 1, 17,
            &mut cred as *mut Ucred as *mut std::ffi::c_void,
            &mut len,
        )
    };
    if rc != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(cred)
}

extern "C" {
    fn getsockopt(
        fd: i32, level: i32, optname: i32,
        optval: *mut std::ffi::c_void, optlen: *mut u32,
    ) -> i32;
    fn getgrnam(name: *const i8) -> *const Group;
    fn chown(path: *const i8, owner: u32, group: u32) -> i32;
    fn geteuid() -> u32;
}

#[repr(C)]
struct Group {
    gr_name: *const i8,
    gr_passwd: *const i8,
    gr_gid: u32,
    gr_mem: *const *const i8,
}

/// The gid of a named group, if it exists.
pub fn group_gid(name: &str) -> Option<u32> {
    let c = std::ffi::CString::new(name).ok()?;
    let g = unsafe { getgrnam(c.as_ptr()) };
    if g.is_null() {
        return None;
    }
    Some(unsafe { (*g).gr_gid })
}

/// The peer's supplementary groups, from `/proc/<pid>/status`.
///
/// `SO_PEERCRED` gives only the PRIMARY gid, and `usermod -aG symbiot ek` adds
/// a SUPPLEMENTARY group — which is the normal way a user is granted access. An
/// earlier version checked the primary gid alone and would have refused every
/// correctly configured user on a real install.
pub fn peer_groups(pid: i32) -> Vec<u32> {
    let path = format!("/proc/{pid}/status");
    let Ok(f) = std::fs::File::open(&path) else { return Vec::new() };
    let mut text = String::new();
    use std::io::Read as _;
    if f.take(16 * 1024).read_to_string(&mut text).is_err() {
        return Vec::new();
    }
    text.lines()
        .find(|l| l.starts_with("Groups:"))
        .map(|l| {
            l.trim_start_matches("Groups:")
                .split_whitespace()
                .filter_map(|g| g.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Behaviour 2: root, or a member of group `symbiot`, and nobody else.
///
/// Separated from the socket so it is testable without a connection: this is
/// the decision that keeps every other user on the machine out of the event
/// stream, and it should not only be exercised by an integration test.
pub fn is_authorised(cred: Ucred, symbiot_gid: Option<u32>, supplementary: &[u32]) -> bool {
    if cred.uid == 0 {
        return true;
    }
    match symbiot_gid {
        // If the group does not exist, no non-root user can be in it. Failing
        // CLOSED matters: treating "group missing" as "allow" would open the
        // socket to every user on a misconfigured install.
        None => false,
        Some(gid) => cred.gid == gid || supplementary.contains(&gid),
    }
}

/// The pipeline state the read tools serve from. One lock, because these are
/// read tools answering a human's question and the pipeline updates them from
/// one thread.
///
/// ponytail: one mutex over all three. Split it if a tool call is ever seen
/// blocking the pipeline's pump.
pub struct PipelineState {
    pub destinations: crate::destinations::Table,
    pub rollup: crate::rollup::Rollup,
    pub lookups: crate::enrich::LookupService,
}

impl Default for PipelineState {
    fn default() -> Self {
        Self {
            destinations: crate::destinations::Table::default(),
            // The spec's defaults: rollup.keep_exited_min 30,
            // rollup.max_processes 5000.
            rollup: crate::rollup::Rollup::new(30, 5_000),
            lookups: crate::enrich::LookupService::default(),
        }
    }
}

pub struct Services {
    pub registry: ToolRegistry,
    pub health: Arc<Health>,
    pub store: Arc<Mutex<EventStore>>,
    pub agent_id: String,
    pub hostname: String,
    pub version: String,
    /// Events fanned out to live subscribers.
    pub live: Arc<Mutex<Vec<Arc<Mutex<SubscriptionSet>>>>>,
    pub pipeline: Arc<Mutex<PipelineState>>,
    /// The write path: profiles, the plans in flight, and the audit chain.
    /// One mutex rather than four, because every write touches all of them
    /// and a plan half-recorded in the audit is worse than a slower lock.
    pub write: Arc<Mutex<crate::writeapi::WriteState>>,
}

/// Run one write-path method.
///
/// The actor is the one the client declared at `system.hello` and the server
/// already checked it may claim. An anonymous client gets `copilot`, the only
/// actor kind that may not write at all — so a client that never said who it
/// is cannot change anything, which is the safe default rather than an error
/// that invites a retry with a louder claim.
fn write_call(
    svc: &Arc<Services>,
    actor: Option<&str>,
    method: &str,
    params: &Value,
    id: Value,
) -> Value {
    let actor = actor.unwrap_or("copilot:anonymous");
    let now = crate::normalize::now_rfc3339();
    let mut st = svc.write.lock().expect("write");

    // The destinations table is taken out of the pipeline for the duration of
    // the call, because `destinations.set_verdict` writes to it. Taking it out
    // and putting it back in ONE place keeps the two locks from nesting in
    // two different orders, which is how a deadlock gets in.
    if method == "actions.plan" {
        if let Some(steps)=params["steps"].as_array() {
            for step in steps {
                let name=step["tool"].as_str().unwrap_or("");
                let Some(d)=svc.registry.get(name) else {return err(id,-32601,"Unknown plan tool","NOT_FOUND");};
                let args=step.get("args").cloned().unwrap_or(json!({}));
                if let Err(e)=validate_args(&d["input_schema"],&args,""){return err(id,-32602,&e,"INVALID_ARGS");}
            }
        }
    }
    if method=="terminal.run" {
        let Some(d)=svc.registry.get("terminal.run") else{return err(id,-32601,"Command service is unavailable","NOT_FOUND")};
        if let Err(e)=validate_args(&d["input_schema"],params,""){return err(id,-32602,&e,"INVALID_ARGS")}
    }
    let mut p = svc.pipeline.lock().expect("pipeline");
    let mut dests = std::mem::take(&mut p.destinations);

    let r = match method {
        "terminal.session" => crate::native_terminal::session(&mut st,actor,params,&now),
        "terminal.run" => crate::writeapi::run_manual_command(&mut st,actor,params,&now),
        "actions.plan" => crate::writeapi::create(&mut st, actor, params, &now, &mut dests),
        "actions.confirm" => crate::writeapi::confirm(&mut st, actor, params, &now, &mut dests),
        "actions.cancel" => crate::writeapi::cancel(&mut st, actor, params, &now),
        "actions.retry_step" | "actions.skip_step" => {
            crate::writeapi::step_control(&mut st, actor, method, params, &now, &mut dests)
        }
        "actions.get" => crate::writeapi::get(&mut st, params),
        "actions.list" => Ok(crate::writeapi::list(&st)),
        "audit.query" => Ok(crate::writeapi::audit_query(&st, params)),
        "alerts.query" => Ok(crate::writeapi::alerts_query(&st, params)),
        "alerts.get" => {
            let aid = params["id"].as_str().unwrap_or("");
            match st.alerts.get(aid) {
                Some(a) => Ok(json!({"alert": a})),
                None => Err(crate::writeapi::WriteError {
                    message: format!("no alert {aid}"),
                    code: "NOT_FOUND",
                    step: None,
                }),
            }
        }
        // A triage decision is a write: it needs the actor and it writes an
        // audit record. `alerts.set_status` is NOT routed through a plan,
        // though — `tool-api.md` §1 lists it as its own method, and it
        // changes Symbiot's own records rather than the machine. Making a
        // human confirm their own triage twice is how a product teaches
        // someone to click through confirmations.
        "alerts.set_status" => crate::writeapi::alert_status(&mut st, actor, params, &now),
        "ml.set_label" => {
            if actor_kind(actor)!="human" {Err(crate::writeapi::WriteError{message:"Only a local human may label training data".into(),code:"DENIED_BY_ACTOR",step:None})}
            else {match crate::workspace::execute(&st.workspace,"ml.set_label",params,actor,false) {
                Ok(v)=>{st.audit.append("ml.set_label","",actor,&now,crate::workspace::clean(params));Ok(v)},
                Err(message)=>Err(crate::writeapi::WriteError{message,code:"INVALID_ARGS",step:None})
            }}
        },
        other => Err(crate::writeapi::WriteError {
            message: format!("{other} is not an actions method"),
            code: "NOT_FOUND",
            step: None,
        }),
    };
    p.destinations = dests;

    match r {
        Ok(v) => ok(id, v),
        Err(e) => {
            // The data code carries the meaning; the numeric code follows the
            // shape tool-api.md already uses for each.
            let num = match e.code {
                "INVALID_ARGS" => -32602,
                "NOT_FOUND" => -32601,
                _ => -32000,
            };
            match e.step {
                // The step id travels with the code, so a client told
                // "denied" also knows WHICH step to change.
                Some(step) => json!({"jsonrpc":"2.0","id":id,
                    "error":{"code":num,"message":e.message,
                             "data":{"code":e.code,"step":step}}}),
                None => err(id, num, &e.message, e.code),
            }
        }
    }
}

fn err(id: Value, code: i64, message: &str, data_code: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,
           "error":{"code":code,"message":message,"data":{"code":data_code}}})
}

fn ok(id: Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

/// Create the listener. Behaviour 1: `0660 root:symbiot`, and a stale socket
/// file is replaced.
///
/// Returns the listener and, when group ownership could NOT be set, the reason.
/// A caller that ignores the reason ships a socket that looks right — mode
/// `0660` — while being `root:root`, which denies every non-root member of the
/// `symbiot` group. That is the exact failure D-071 exists to prevent, and an
/// earlier version of this function had a comment saying chown "needs root"
/// without ever calling it, so the socket was never group-owned on a real
/// install and nothing noticed until the package could be installed at all.
pub fn bind(path: &Path) -> std::io::Result<(UnixListener, Option<String>)> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Behaviour 1: a stale socket file is replaced at start. A previous
    // unclean stop leaves the file behind and bind would fail with EADDRINUSE,
    // which would make a crash require manual cleanup before restart.
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    let l = UnixListener::bind(path)?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o660))?;
    let mut warnings: Vec<String> = Vec::new();
    if let Some(w) = set_socket_group(path, "symbiot") {
        warnings.push(w);
    }
    if let Some(w) = open_socket_directory(path, "symbiot") {
        warnings.push(w);
    }
    Ok((l, if warnings.is_empty() { None } else { Some(warnings.join("; ")) }))
}

/// Let the group traverse the socket's directory.
///
/// Connecting to a Unix socket requires EXECUTE permission on every directory
/// in its path, so a perfectly group-owned `0660 root:symbiot` socket is still
/// unreachable if its parent is not. `RuntimeDirectory=symbiot` with
/// `RuntimeDirectoryMode=0750` and no `Group=` makes systemd create
/// `/run/symbiot` as `root:root`, and a non-root group member then fails at
/// `connect` with EACCES — before the Agent's own authorization is ever
/// consulted, so no amount of correctness in `is_authorised` helps and the
/// socket's own `ls -l` looks right.
///
/// Only a directory NAMED after the group is touched. The Agent must never
/// chown a shared directory: a `--dev` socket in `/tmp` would otherwise hand
/// `/tmp` to the group, which is far worse than the problem being fixed.
fn open_socket_directory(path: &Path, group: &str) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let dir = path.parent()?;
    if dir.file_name().and_then(|n| n.to_str()) != Some(group) {
        return Some(format!(
            "the socket directory {} is not named after the group, so it was \
             left alone; a non-root member of {group} can only connect if that \
             directory already allows it",
            dir.display()
        ));
    }
    let Some(gid) = group_gid(group) else {
        return Some(format!("group {group} does not exist, so {} was left alone",
                            dir.display()));
    };
    let c = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: the pointer is valid for the duration of the call. u32::MAX is
    // -1, meaning "leave the owner alone".
    if unsafe { chown(c.as_ptr() as *const i8, u32::MAX, gid) } != 0 {
        let err = std::io::Error::last_os_error();
        return Some(format!("chown of {} to group {group} failed: {err}", dir.display()));
    }
    // 0750, not 0755: the group may traverse, everyone else may not. Setting
    // the mode as well as the group matters, because a directory created with
    // a stricter mode would still exclude the group after the chown.
    if let Err(e) = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o750)) {
        return Some(format!("chmod 0750 of {} failed: {e}", dir.display()));
    }
    None
}

/// Give the socket away to a group, leaving the owner alone.
///
/// `-1` as the uid means "do not change the owner"; passing `0` would be a
/// different operation that happens to look the same when already root.
fn set_socket_group(path: &Path, group: &str) -> Option<String> {
    let Some(gid) = group_gid(group) else {
        return Some(format!(
            "group {group} does not exist on this system, so the socket stays \
             owned by the running user; only root can reach it"
        ));
    };
    let c = match std::ffi::CString::new(path.as_os_str().as_encoded_bytes()) {
        Ok(c) => c,
        Err(e) => return Some(format!("socket path is not a valid C string: {e}")),
    };
    // SAFETY: both pointers are valid for the duration of the call.
    let rc = unsafe { chown(c.as_ptr() as *const i8, u32::MAX, gid) };
    if rc == 0 {
        return None;
    }
    let err = std::io::Error::last_os_error();
    if unsafe { geteuid() } != 0 {
        // Running unprivileged (a developer `--dev` run) is a legitimate case,
        // so say which case it is rather than reporting a bare EPERM.
        Some(format!(
            "not root, so the socket is owned by the running user instead of \
             root:{group} ({err})"
        ))
    } else {
        Some(format!("chown to group {group} (gid {gid}) failed: {err}"))
    }
}

pub struct Server {
    pub services: Arc<Services>,
    clients: Arc<AtomicUsize>,
}

impl Server {
    pub fn new(services: Services) -> Self {
        Self { services: Arc::new(services), clients: Arc::new(AtomicUsize::new(0)) }
    }

    pub fn client_count(&self) -> usize {
        self.clients.load(Ordering::Relaxed)
    }

    /// Serve until `stop` is set.
    ///
    /// The listener is NON-BLOCKING and polled, rather than `incoming()` being
    /// left to block. A blocking accept never returns on SIGTERM, so the
    /// process could only die by the forced exit — reporting code 5 ("a
    /// component hung") for an orderly stop, which is precisely the signal
    /// behaviour 5 reserves for a real hang.
    pub fn serve(
        &self,
        listener: UnixListener,
        symbiot_gid: Option<u32>,
        dev_allow_uid: Option<u32>,
        stop: Arc<std::sync::atomic::AtomicBool>,
    ) {
        listener
            .set_nonblocking(true)
            .expect("a non-blocking listener");
        while !stop.load(Ordering::Relaxed) {
            let stream = match listener.accept() {
                Ok((s, _)) => s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50));
                    continue;
                }
                Err(_) => continue,
            };
            // Connections are blocking even though the listener is not;
            // inheriting non-blocking would turn every read into a spin.
            let _ = stream.set_nonblocking(false);

            // Behaviour 7: the 21st client is told why and closed.
            if self.clients.load(Ordering::Relaxed) >= MAX_CLIENTS {
                let mut s = stream;
                let _ = writeln!(
                    s,
                    "{}",
                    err(Value::Null, -32000,
                        &format!("at most {MAX_CLIENTS} concurrent clients"),
                        "RATE_LIMITED")
                );
                continue;
            }

            // Behaviour 2: checked BEFORE any other message is read.
            match peer_cred(&stream) {
                Ok(cred)
                    if is_authorised(cred, symbiot_gid, &peer_groups(cred.pid))
                        // --dev allows the user running the Agent to connect to
                        // their own socket in /tmp, because group `symbiot`
                        // does not exist on a developer machine. Never set
                        // outside --dev.
                        || dev_allow_uid == Some(cred.uid) => {}
                _ => {
                    let mut s = stream;
                    let _ = writeln!(
                        s,
                        "{}",
                        err(Value::Null, -32000,
                            "not root and not in group symbiot", "NOT_AUTHENTICATED")
                    );
                    continue;
                }
            }

            let svc = self.services.clone();
            let n = self.clients.clone();
            n.fetch_add(1, Ordering::Relaxed);
            std::thread::spawn(move || {
                serve_one(stream, svc);
                n.fetch_sub(1, Ordering::Relaxed);
            });
        }
    }
}

fn serve_one(stream: UnixStream, svc: Arc<Services>) {
    let w = Arc::new(Mutex::new(stream.try_clone().expect("clone")));
    let subs = Arc::new(Mutex::new(SubscriptionSet::default()));
    svc.live.lock().expect("live").push(subs.clone());

    // Behaviour 1 of event-subscriptions: push every 100 ms or 200 items.
    {
        let (w, subs) = (w.clone(), subs.clone());
        let health = svc.health.clone();
        // health-and-metrics behaviour 3: a live subscriber learns about a
        // pause within 1 s. This loop already wakes every BATCH_MS (100 ms),
        // so the push rides on it rather than adding a second timer that
        // could drift away from it.
        //
        // Seeded with the CURRENT epoch, not 0: a client that connects while
        // the Agent is already paused reads the state from `system.hello` and
        // `system.status`, so pushing it immediately would be an event for
        // something that did not just happen.
        let mut pushed_epoch = health.state_epoch();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(BATCH_MS));
            let epoch = health.state_epoch();
            if epoch != pushed_epoch {
                let note = json!({"jsonrpc":"2.0","method":"system.push",
                    "params":{"paused": health.state() == crate::health::CaptureState::Paused,
                              "capture": health.state().as_str()}});
                if send(&w, &note).is_err() {
                    return;
                }
                // After the write only for readability; the ordering makes no
                // difference, because a failed write returns and there is no
                // later iteration to read this. An earlier comment here
                // claimed it prevented a lost notification, which was wrong —
                // a mutation that moved it changed no observable behaviour.
                pushed_epoch = epoch;
            }
            let batches = { subs.lock().expect("subs").batches() };
            if batches.is_empty() {
                // Nothing to send, but the connection may be gone; a zero-byte
                // write is how that is noticed without a read.
                if w.lock().expect("w").write_all(b"").is_err() {
                    return;
                }
                continue;
            }
            for (id, items, dropped) in batches {
                let note = json!({"jsonrpc":"2.0","method":"events.push",
                    "params":{"subscription": id, "items": items, "dropped": dropped}});
                if send(&w, &note).is_err() {
                    return;
                }
            }
        });
    }

    let mut hello = false;
    let mut actor: Option<String> = None;
    let mut connection_actor: Option<String> = None;
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let Ok(line) = line else { break };
        // Behaviour 4: over 4 MB, or not valid single-line JSON, closes the
        // connection with a parse error.
        if line.len() > MAX_MSG {
            let _ = send(&w, &err(Value::Null, -32600,
                                  "message exceeds 4 MB", "INVALID_ARGS"));
            break;
        }
        if line.trim().is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                let _ = send(&w, &err(Value::Null, -32700,
                                      &format!("parse error: {e}"), "INVALID_ARGS"));
                break; // behaviour 4 says CLOSE, not continue
            }
        };
        // A request with NO `id` member is a Notification, and JSON-RPC 2.0
        // §4.1 says it MUST NOT be answered. Answering one sends the client a
        // frame it has no waiter for, which a client that correlates by id
        // either discards silently or mistakes for the answer to its NEXT
        // request. `id: null` is NOT the same thing — that is a request whose
        // id happens to be null, and it does get a reply — so this looks at
        // whether the member is present rather than at its value.
        let notification = !req.as_object().map_or(false, |o| o.contains_key("id"));
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(json!({}));

        // `reply` is sent only for a request. Errors below still compute a
        // reply rather than returning early, so a notification takes exactly
        // the same path and cannot diverge from it.
        macro_rules! answer {
            ($v:expr) => {{
                if !notification && send(&w, &$v).is_err() {
                    break;
                }
                continue;
            }};
        }

        // Behaviour 3: any method before hello is NOT_AUTHENTICATED.
        if !hello && method != "system.hello" {
            answer!(err(id, -32000, "system.hello must come first", "NOT_AUTHENTICATED"));
        }

        // Bind direct execution to hello; an operator cannot elevate its
        // identity alongside a command or by repeating hello.
        if hello && matches!(method,"terminal.run"|"terminal.session"|"actions.confirm"|"system.hello") && params["actor"].as_str().is_some_and(|a|Some(a)!=connection_actor.as_deref()) {
            answer!(err(id.clone(),-32000,"The established connection identity cannot be changed for terminal execution","DENIED_BY_ACTOR"));
        }
        // Behaviour 6: a declared actor must be one a local client may claim.
        if let Some(a) = params.get("actor").and_then(|a| a.as_str()) {
            if !LOCAL_ACTORS.contains(&actor_kind(a)) {
                answer!(err(id.clone(), -32000,
                    &format!("a local client may not act as \"{a}\""), "DENIED_BY_ACTOR"));
            }
            actor = Some(a.to_string());
        }

        let t0 = Instant::now();
        let effective_actor=if matches!(method,"terminal.run"|"terminal.session"|"actions.confirm"){connection_actor.as_deref()}else{actor.as_deref()};
        let mut reply = dispatch(&svc, &subs, &mut hello, effective_actor, method,
                              &params, id.clone());
        if method=="system.hello" && reply.get("result").is_some(){if connection_actor.is_none(){connection_actor=Some(actor.clone().unwrap_or_else(||"copilot:anonymous".into()));}reply["result"]["viewer_uid"]=json!(peer_cred(&w.lock().expect("writer")).ok().map(|c|c.uid));}
        svc.health.record_latency("proc", t0.elapsed().as_micros() as u64);

        // The notification still RAN — only its answer is withheld.
        if !notification && send(&w, &reply).is_err() {
            break;
        }
    }

    // event-subscriptions behaviour 6: disconnect frees everything.
    subs.lock().expect("subs").clear();
    svc.live
        .lock()
        .expect("live")
        .retain(|s| !Arc::ptr_eq(s, &subs));
}

fn dispatch(
    svc: &Arc<Services>,
    // THIS connection's subscriptions. Passed in rather than looked up in
    // `live`: an earlier version used `live.last()`, which is whichever client
    // connected most recently, so with two clients one could subscribe into the
    // other's set and receive its events.
    subs: &Arc<Mutex<SubscriptionSet>>,
    hello: &mut bool,
    actor: Option<&str>,
    method: &str,
    params: &Value,
    id: Value,
) -> Value {
    match method {
        "system.hello" => {
            // Behaviour 3: a protocol major other than 1 is PROTOCOL_VERSION.
            let p = params["protocol"].as_str().unwrap_or("1.0");
            let major = p.split('.').next().and_then(|m| m.parse::<u32>().ok());
            if major != Some(1) {
                return err(id, -32001,
                    &format!("this Agent speaks {PROTOCOL}, client asked for {p}"),
                    "PROTOCOL_VERSION");
            }
            *hello = true;
            ok(id, json!({
                "protocol": PROTOCOL,
                "agent": {"id": svc.agent_id, "hostname": svc.hostname,
                          "version": svc.version},
                "role": "owner",
                "features": ["subscriptions"],
                "remote_operator_enabled": false
            }))
        }
        "system.ping" => ok(id, json!({"pong": true})),
        "system.status" => {
            let mut status=svc.health.status();let st=svc.write.lock().expect("write");
            status["geo"]=crate::geo::status();
            status["capabilities"]=crate::capabilities::report();
            status["active_profile"]=json!(st.profiles.active_name());
            let w=st.workspace.lock().expect("workspace");
            status["geo"]["home"]=w.data["geo_home"].clone();
            status["deep_inspection"]=json!({"enabled":w.proxy.is_some(),"tls_interception":false,"scope":"explicit_proxy"});
            ok(id,status)
        },
        "tools.list" => ok(id, json!({"tools": svc.registry.list(actor.map(actor_kind), false)})),
        "tools.call" => {
            let name = params["tool"].as_str().unwrap_or("");
            let Some(d) = svc.registry.get(name) else {
                return err(id, -32601, &format!("no tool {name}"), "NOT_FOUND");
            };
            let args = params.get("args").cloned().unwrap_or(json!({}));
            if d["effect"]=="read" && !d["actors"].as_array().is_some_and(|a|a.iter().any(|v|v.as_str()==Some(actor.map(actor_kind).unwrap_or("copilot")))){return err(id,-32000,"This actor cannot read this resource","DENIED_BY_ACTOR");}
            // tool-registry behaviour 2: validate before dispatch.
            if let Err(e) = validate_args(&d["input_schema"], &args, "") {
                return err(id, -32602, &e, "INVALID_ARGS");
            }
            // Behaviour 5: read tools go straight through; write and
            // destructive calls without a plan are NEEDS_PLAN.
            match d["effect"].as_str() {
                Some("read") => call_read(svc, name, &args, id),
                _ if name == "ml.set_label" => write_call(svc, actor, "ml.set_label", &args, id),
                _ if params.get("plan").is_none() => err(
                    id, -32000,
                    &format!("{name} is a {} tool and needs a plan",
                             d["effect"].as_str().unwrap_or("write")),
                    "NEEDS_PLAN",
                ),
                // A write arrives naming the plan that authorised it. The
                // plan is where the gate was decided and where the step ran,
                // so this returns that plan rather than running anything a
                // second time — a tool call that re-ran a confirmed step
                // would apply it twice.
                _ => {
                    let p = params.get("plan").cloned().unwrap_or(json!({}));
                    let plan_id = p.as_str().map(|s| json!({"plan": s})).unwrap_or(p);
                    write_call(svc, actor, "actions.get", &plan_id, id)
                }
            }
        }
        // `tool-api.md` §1's actions and audit methods. There is no
        // `actions.execute`: `actions.plan` runs what needs no permission and
        // `actions.confirm` runs the step it confirms.
        "actions.plan" | "actions.confirm" | "actions.cancel" | "actions.retry_step"
        | "actions.skip_step" | "actions.get" | "actions.list" | "audit.query"
        | "alerts.query" | "alerts.get" | "alerts.set_status" | "ml.set_label" | "terminal.run" | "terminal.session" =>
            write_call(svc, actor, method, params, id),
        "events.query" => {
            let limit = params["limit"].as_u64().unwrap_or(200);
            if limit == 0 || limit > 1000 {
                return err(id, -32602,
                           "limit must be 1..1000 (tool-api.md §3)", "INVALID_ARGS");
            }
            // Two contracts disagree about this parameter's NAME:
            // `tool-api.md` §3 calls it `cursor` (opaque) and
            // `event-subscriptions` behaviour 5 calls it `after_sequence`.
            // The mock-agent implements the first and this Agent implemented
            // the second, so the App worked against one and not the other.
            //
            // Both are accepted rather than picking a winner here, because
            // choosing would silently break whichever client used the other
            // name. The cursor this Agent RETURNS is a sequence number as a
            // string, so the two mean the same thing. NEEDS EK: one of the
            // two contracts should drop its name.
            let after = params["after_sequence"]
                .as_u64()
                .or_else(|| params["cursor"].as_u64())
                .or_else(|| params["cursor"].as_str().and_then(|c| c.parse().ok()))
                .unwrap_or(0);
            match svc.store.lock().expect("store").query(limit, after) {
                Ok(items) => {
                    // The cursor is the NEWEST sequence in the page, not the
                    // oldest. The filter is `seq > cursor` and the order is
                    // newest-first, so a client that sent back the oldest
                    // would be re-delivered the whole page it just had. An
                    // earlier version did exactly that, and a test of mine
                    // asserted it with a comment that sounded right.
                    //
                    // That makes this parameter a TAIL cursor: "everything
                    // newer than what I have". Paging further back into
                    // history would need a `before_sequence`, which no
                    // contract defines. NEEDS EK if deep paging is wanted.
                    let cursor = items
                        .iter()
                        .filter_map(|e| e["event"]["sequence"].as_u64())
                        .max()
                        .map(|s| s.to_string());
                    ok(id, json!({"items": items, "cursor": cursor}))
                }
                Err(e) => err(id, -32000, &format!("{e}"), "INTERNAL"),
            }
        }
        "events.subscribe" => {
            let filter = match Filter::compile(params) {
                Ok(f) => f,
                Err(e) => return err(id, -32602, &e, "INVALID_ARGS"),
            };
            match subs.lock().expect("subs").add(filter) {
                Ok(sid) => ok(id, json!({"subscription": sid})),
                // event-subscriptions behaviour 3's limit.
                Err(e) => err(id, -32000, &e, "RATE_LIMITED"),
            }
        }
        "events.unsubscribe" => {
            let sid = params["subscription"].as_str().unwrap_or("");
            // Only this connection's own subscriptions, so one client cannot
            // cancel another's.
            let removed = subs.lock().expect("subs").remove(sid);
            if removed {
                ok(id, json!({"ok": true}))
            } else {
                err(id, -32602, "no such subscription", "NOT_FOUND")
            }
        }
        // Reads /proc directly rather than through `Services`: there is no
        // per-call state to hold, and threading a proc root through every
        // construction site would be a field that only a test ever sets.
        "rules.list" => {
            let st = svc.write.lock().expect("write");
            ok(id, st.rules.to_json())
        }
        "pairing.list_clients" => {
            let st = svc.write.lock().expect("write");
            let items: Vec<Value> = st
                .pairing
                .list()
                .into_iter()
                .map(|c| json!({
                    "id": c.id,
                    // REMOTE, both of them: the peer's own display name and
                    // its certificate fingerprint. The App renders the name
                    // as plain text and never puts either into the `symbiot
                    // pair` command it tells a user to paste into a root
                    // shell (P5).
                    "name": c.name,
                    "role": c.role.as_str(),
                    "fingerprint": c.fingerprint,
                    "paired_at": c.paired_at,
                    "last_seen": c.last_seen,
                }))
                .collect();
            ok(id, json!({
                "items": items,
                // Said out loud, because an empty list has two very different
                // meanings and only one of them is true here.
                "note": "pairing needs TLS, which this build does not have, and \
                         the list is held in memory and does not survive a restart",
            }))
        }
        "system_map.get_process_tree" => {
            ok(id, crate::proctree::tree(std::path::Path::new("/proc")))
        }
        other => err(id, -32601,
                     &format!("{other} is not implemented in this build"), "NOT_FOUND"),
    }
}

/// The read tools increment 0 serves.
fn call_read(svc: &Arc<Services>, name: &str, args: &Value, id: Value) -> Value {
    use crate::destinations::{to_json, Table, Verdict};
    match name {
        "system.modules" => ok(id, json!({"modules": svc.health.status()["modules"]})),
        "system.capabilities" => ok(id,crate::capabilities::report()),
        "geo.status" => {
            let mut status=crate::geo::status();let st=svc.write.lock().expect("write");status["home"]=st.workspace.lock().expect("workspace").data["geo_home"].clone();ok(id,status)
        }
        "geo.lookup" => {
            if args["ip"].as_str().and_then(|ip|ip.parse::<std::net::IpAddr>().ok()).is_none(){return err(id,-32602,"A valid IP address is required","INVALID_ARGS");}
            let mut record=json!({"ip":args["ip"],"geo":{}});crate::geo::enrich(&mut record);ok(id,record)
        }
        "config.get" => {
            let section = args["section"].as_str().unwrap_or("capture");
            let st=svc.write.lock().expect("write");
            match st.effective_config.get(section) {Some(values)=>ok(id,json!({"section":section,"values":values})),None=>err(id,-32602,"Unknown or unavailable configuration section","INVALID_ARGS")}
        }
        "destinations.list" => {
            let p = svc.pipeline.lock().expect("pipeline");
            // An unknown verdict string is an ERROR, not "no filter": silently
            // returning everything for a typo is the one answer a caller
            // cannot tell from a real empty result. The enum in the schema
            // catches it first; this is the second line.
            let verdict = match args.get("verdict").and_then(|v| v.as_str()) {
                None => None,
                Some(s) => match Verdict::parse(s) {
                    Some(v) => Some(v),
                    None => return err(id, -32602,
                                       &format!("verdict \"{s}\" is not ok|watch|flagged"),
                                       "INVALID_ARGS"),
                },
            };
            let items: Vec<Value> = p
                .destinations
                .list(
                    args["since"].as_str(),
                    verdict,
                    args["process"].as_str(),
                    args["country"].as_str(),
                    args["limit"].as_u64().unwrap_or(200) as usize,
                )
                .into_iter()
                .map(|r| to_json(r, p.destinations.verdict(&r.ip)))
                .collect();
            ok(id, json!({"items": items}))
        }
        "destinations.get" => {
            let ip = args["ip"].as_str().unwrap_or("");
            // Through key_for, so a LAN address resolves to its aggregate
            // rather than reporting "not found" for a host the cache has
            // deliberately grouped.
            let key = Table::key_for(ip);
            let p = svc.pipeline.lock().expect("pipeline");
            match p.destinations.get(&key) {
                Some(r) => ok(id, json!({"destination": to_json(r, p.destinations.verdict(&key))})),
                None => err(id, -32601, &format!("no destination {ip}"), "NOT_FOUND"),
            }
        }
        "network.group_destinations" => {
            let requested:std::collections::HashSet<(u32,u64)>=args["processes"].as_array().into_iter().flatten().filter_map(|v|Some((u32::try_from(v["pid"].as_u64()?).ok()?,v["start_ms"].as_u64()?))).collect();
            let p=svc.pipeline.lock().expect("pipeline");
            let rows:Vec<_>=p.rollup.snapshot(None,None).into_iter().filter(|r|requested.contains(&(r.pid.pid,r.pid.start_ms))).collect();
            let mut ips=std::collections::BTreeSet::new();let mut open=0u64;let mut total=0u64;
            for r in &rows {ips.extend(r.dests.iter().cloned());open+=r.counts.open as u64;total+=r.counts.total as u64;}
            let count=ips.len();let items:Vec<_>=ips.into_iter().take(1000).map(|ip|{let key=Table::key_for(&ip);let mut v=p.destinations.get(&key).map(|r|to_json(r,p.destinations.verdict(&key))).unwrap_or(json!({"verdict":null}));v["programs"]=json!(rows.iter().filter(|r|r.dests.contains(&ip)).map(|r|json!({"pid":r.pid.pid,"start_ms":r.pid.start_ms,"executable":r.exe,"hash":if r.exe_hash.is_empty(){Value::Null}else{json!(r.exe_hash)}})).collect::<Vec<_>>());v["ip"]=json!(ip);v["scope_observed"]=json!(true);crate::geo::enrich(&mut v);v}).collect();
            ok(id,json!({"items":items,"matched_processes":rows.len(),"requested_processes":requested.len(),"connections":{"open":open,"total":total},"destination_count":count,"truncated":count>1000}))
        }
        "network.process_rollup" => {
            let p = svc.pipeline.lock().expect("pipeline");
            let pid = rollup_pid(args);
            let items: Vec<Value> = p
                .rollup
                .snapshot(pid.as_ref(), args["exe_hash"].as_str())
                .iter()
                .map(|e| rollup_json(e, &p))
                .collect();
            ok(id, json!({"items": items}))
        }
        "network.process_destinations" => {
            let p = svc.pipeline.lock().expect("pipeline");
            let pid = rollup_pid(args);
            let items = p
                .rollup
                .destinations(pid.as_ref(), args["exe_hash"].as_str(), &p.destinations);
            ok(id, json!({"items": items}))
        }
        // Reads /proc directly rather than through `Services`: there is no
        // per-call state to hold, and threading a proc root through every
        // construction site would be a field that only a test ever sets.
        "rules.list" => {
            let st = svc.write.lock().expect("write");
            ok(id, st.rules.to_json())
        }
        "pairing.list_clients" => {
            let st = svc.write.lock().expect("write");
            let items: Vec<Value> = st
                .pairing
                .list()
                .into_iter()
                .map(|c| json!({
                    "id": c.id,
                    // REMOTE, both of them: the peer's own display name and
                    // its certificate fingerprint. The App renders the name
                    // as plain text and never puts either into the `symbiot
                    // pair` command it tells a user to paste into a root
                    // shell (P5).
                    "name": c.name,
                    "role": c.role.as_str(),
                    "fingerprint": c.fingerprint,
                    "paired_at": c.paired_at,
                    "last_seen": c.last_seen,
                }))
                .collect();
            ok(id, json!({
                "items": items,
                // Said out loud, because an empty list has two very different
                // meanings and only one of them is true here.
                "note": "pairing needs TLS, which this build does not have, and \
                         the list is held in memory and does not survive a restart",
            }))
        }
        "system_map.get_process_tree" => {
            ok(id, crate::proctree::tree(std::path::Path::new("/proc")))
        }
        name if name.starts_with("traffic.") || name.starts_with("privacy.") || name.starts_with("ml.") || name.starts_with("terminal.") || name.starts_with("checkpoints.") || name.starts_with("canvas.") => {
            let shared=svc.write.lock().expect("write").workspace.clone();
            let w=shared.lock().expect("workspace");
            match w.read(name,args) {Ok(v)=>ok(id,v),Err(e)=>err(id,-32000,&e,"SERVICE_ERROR")}
        }
        other => err(id, -32601,
                     &format!("{other} is not implemented in increment 0"), "NOT_FOUND"),
    }
}

/// A pid filter needs BOTH halves. A pid without its start time would match a
/// reused pid belonging to a different program, so half an identity is no
/// filter at all.
fn rollup_pid(args: &Value) -> Option<crate::rollup::Pid> {
    Some(crate::rollup::Pid {
        pid: args["pid"].as_u64()? as u32,
        start_ms: args["start_ms"].as_u64()?,
    })
}

fn rollup_json(e: &crate::rollup::Entry, p: &PipelineState) -> Value {
    json!({
        "pid": e.pid.pid,
        "start_ms": e.pid.start_ms,
        "executable": e.exe,
        "exe_hash": if e.exe_hash.is_empty(){Value::Null}else{json!(e.exe_hash)},
        "destinations": e.dests,
        "bytes_available": false,
        "self": e.is_self,
        "exited_at": e.exited_at,
        "connections": {"open": e.counts.open, "total": e.counts.total},
        "unique_destinations": e.counts.unique_destinations,
        "bytes": {"out": e.counts.bytes_out, "in": e.counts.bytes_in},
        "verdicts": {"ok": e.counts.ok, "watch": e.counts.watch,
                     "flagged": e.counts.flagged},
        "line": crate::rollup::verdict_line(e, &p.destinations, |_| None),
    })
}

fn send(w: &Arc<Mutex<UnixStream>>, v: &Value) -> std::io::Result<()> {
    let mut s = serde_json::to_string(v).expect("serialize");
    debug_assert!(!s.contains('\n'), "framing requires one object per line");
    s.push('\n');
    let mut g = w.lock().expect("write lock");
    g.write_all(s.as_bytes())?;
    g.flush()
}
