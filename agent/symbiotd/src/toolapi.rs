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
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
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
            s.as_raw_fd(),
            1,
            17,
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
        fd: i32,
        level: i32,
        optname: i32,
        optval: *mut std::ffi::c_void,
        optlen: *mut u32,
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
    let Ok(f) = std::fs::File::open(&path) else {
        return Vec::new();
    };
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
}

impl Default for PipelineState {
    fn default() -> Self {
        Self {
            destinations: crate::destinations::Table::default(),
            // The spec's defaults: rollup.keep_exited_min 30,
            // rollup.max_processes 5000.
            rollup: crate::rollup::Rollup::new(30, 5_000),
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
    /// Internal local Engine socket injection for deterministic Agent integration tests.
    /// Production uses the fixed local Docker socket candidates.
    pub docker_socket: Option<std::path::PathBuf>,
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
    #[cfg(test)]
    if method == "actions.confirm"
        && std::env::var_os("SYMBIOT_SOCKET_CRASH_AFTER_CONFIRM").as_deref()
            == Some(std::ffi::OsStr::new("1"))
    {
        return write_call_observed(svc, actor, method, params, id, |result, _, state| {
            if result.is_ok() {
                assert_eq!(
                    state.workspace.lock().unwrap().data["geo_home"]["label"],
                    "socket crash home"
                );
                std::process::exit(73);
            }
        });
    }
    write_call_observed(svc, actor, method, params, id, |_, _, _| {})
}

fn begin_action_intent(
    svc: &Arc<Services>,
    plan: &str,
    step: Option<&str>,
    now: &str,
) -> Result<(), crate::writeapi::WriteError> {
    let guard = svc.store.lock().expect("store");
    crate::action_reconciliation::begin(
        &guard.module("action.reconciliation"), plan, step, now,
    ).map_err(|message| crate::writeapi::WriteError {
        code: if message.contains("unresolved outcome") { "OUTCOME_UNKNOWN" } else { "SERVICE_ERROR" },
        message,
        step: step.map(str::to_owned),
    })
}

fn write_call_observed<F>(
    svc: &Arc<Services>,
    actor: Option<&str>,
    method: &str,
    params: &Value,
    id: Value,
    after_apply_before_record: F,
) -> Value
where
    F: FnOnce(
        &Result<Value, crate::writeapi::WriteError>,
        &PipelineState,
        &crate::writeapi::WriteState,
    ),
{
    let actor = actor.unwrap_or("copilot:anonymous");
    let now = crate::normalize::now_rfc3339();
    let mut st = svc.write.lock().expect("write");
    let action_plan = params["plan"].as_str().unwrap_or("");
    let action_step = params["step"].as_str();
    let mut journal_identity: Option<(String, Option<String>)> = None;
    if method == "actions.confirm" {
        if let Err(error) = begin_action_intent(svc, action_plan, action_step, &now) {
            return write_error_response(id, error);
        }
        journal_identity = Some((action_plan.to_owned(), action_step.map(str::to_owned)));
    }

    // The destinations table is taken out of the pipeline for the duration of
    // the call, because `destinations.set_verdict` writes to it. Taking it out
    // and putting it back in ONE place keeps the two locks from nesting in
    // two different orders, which is how a deadlock gets in.
    if method == "actions.plan" {
        if let Some(steps) = params["steps"].as_array() {
            for step in steps {
                let name = step["tool"].as_str().unwrap_or("");
                if name == "file.baseline.reconcile"
                    || name == "docker.reconcile"
                    || name == "file.baseline.stop_watching"
                    || name == "docker.stop_watching"
                    || name == "config_check.runs.start"
                    || name == "lookups.update"
                {
                    return err(id,-32602,"Local inventory and saved configuration controls must be operated directly by a local human from Modules","INVALID_ARGS");
                }
                let Some(d) = svc.registry.get(name) else {
                    return err(id, -32601, "Unknown plan tool", "NOT_FOUND");
                };
                let args = step.get("args").cloned().unwrap_or(json!({}));
                if let Err(e) = validate_args(&d["input_schema"], &args, "") {
                    return err(id, -32602, &e, "INVALID_ARGS");
                }
            }
        }
    }
    if method == "terminal.run" {
        let Some(d) = svc.registry.get("terminal.run") else {
            return err(id, -32601, "Command service is unavailable", "NOT_FOUND");
        };
        if let Err(e) = validate_args(&d["input_schema"], params, "") {
            return err(id, -32602, &e, "INVALID_ARGS");
        }
    }
    let mut p = svc.pipeline.lock().expect("pipeline");
    let mut dests = std::mem::take(&mut p.destinations);

    let r = match method {
        "lookups.update" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a human may update named lookup lists".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let name = params["name"].as_str().unwrap_or("");
                let kind = params["kind"].as_str().unwrap_or("");
                let values = params["values"].as_array().and_then(|rows|
                    rows.iter().map(Value::as_str).map(|value| value.map(str::to_owned)).collect::<Option<Vec<_>>>());
                let append = params["append"].as_bool().unwrap_or(false);
                let next = values.ok_or_else(|| crate::writeapi::WriteError {
                    message: "Lookup values must be an array of strings".into(),
                    code: "INVALID_ARGS", step: None,
                }).and_then(|values| st.lookup_catalog.updated(name, kind, &values, append).map_err(|message| crate::writeapi::WriteError {
                    message, code: "INVALID_ARGS", step: None,
                }));
                match next {
                    Err(error) => Err(error),
                    Ok(next) => {
                        let saved = {
                            let guard = svc.store.lock().expect("store");
                            next.save(&guard.module("lookups"))
                        };
                        match saved {
                            Err(message) => Err(crate::writeapi::WriteError {
                                message, code: "SERVICE_ERROR", step: None,
                            }),
                            Ok(()) => {
                                st.lookups = next.service();
                                st.lookup_catalog = next;
                                st.lookup_error = None;
                                let output = json!({
                                    "revision":st.lookup_catalog.revision,
                                    "digest":st.lookup_catalog.digest(),
                                    "name":name,
                                    "count":st.lookup_catalog.lists[name].values.len()
                                });
                                let rec = st.audit.append("lookups.update", name, actor, &now,
                                    json!({"kind":kind,"count":output["count"],"append":append,"revision":output["revision"]}));
                                match svc.store.lock().expect("store").insert_audit(
                                    rec["id"].as_str().unwrap_or(""), &now, &rec
                                ) {
                                    Ok(()) => Ok(output),
                                    Err(error) => Err(crate::writeapi::WriteError {
                                        message: format!("Lookup revision may be active but its audit record could not be persisted: {error}. Inspect lookups.list before retrying."),
                                        code: "OUTCOME_UNKNOWN", step: None,
                                    }),
                                }
                            }
                        }
                    }
                }
            }
        }
        "content.import" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may import offline content".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let imported = {
                    let store_guard = svc.store.lock().expect("store");
                    crate::content_generations::import_with_keys(
                        &store_guard.module("content.generations"),
                        &now,
                        params["trust"].as_str().unwrap_or(""),
                        &params["content"],
                        &st.content_trust_keys,
                    )
                };
                match imported {
                    Ok(info) => {
                        let rec = st.audit.append("content.import", info["generation"].as_str().unwrap_or(""), actor, &now,
                            json!({"kind":info["kind"],"version":info["version"],"trust":info["trust"],"signing_key_id":info["signing_key_id"],"entry_count":info["entry_count"]}));
                        match svc.store.lock().expect("store").insert_audit(rec["id"].as_str().unwrap_or(""), &now, &rec) {
                            Ok(()) => Ok(info),
                            Err(e) => Err(crate::writeapi::WriteError { message: format!("Content generation {} may be active, but its audit record could not be persisted: {e}. Inspect offline content status before retrying.", info["generation"]), code: "OUTCOME_UNKNOWN", step: None }),
                        }
                    }
                    Err(message) => Err(crate::writeapi::WriteError {
                        message,
                        code: "INVALID_ARGS",
                        step: None,
                    }),
                }
            }
        }
        "file.baseline.stop_watching" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may stop file watching".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let result = {
                    let guard = svc.store.lock().expect("store");
                    crate::file_recovery::stop_watching(&guard.module("file.baseline"))
                };
                match result {
                    Ok(report) => {
                        let rec = st.audit.append(
                            "file.baseline.stop_watching",
                            report["generation"].as_str().unwrap_or(""),
                            actor,
                            &now,
                            json!({"stopped":true}),
                        );
                        match svc.store.lock().expect("store").insert_audit(
                            rec["id"].as_str().unwrap_or(""),
                            &now,
                            &rec,
                        ) {
                            Ok(()) => Ok(report),
                            Err(e) => Err(crate::writeapi::WriteError {
                                message: format!(
                                    "File watcher stopped but its audit record failed: {e}"
                                ),
                                code: "INTERNAL",
                                step: None,
                            }),
                        }
                    }
                    Err(e) => Err(crate::writeapi::WriteError {
                        message: e,
                        code: "SERVICE_ERROR",
                        step: None,
                    }),
                }
            }
        }
        "docker.stop_watching" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may stop Docker event watching".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let result = {
                    let guard = svc.store.lock().expect("store");
                    crate::docker_recovery::stop_watching(&guard.module("docker.inventory"))
                };
                match result {
                    Ok(report) => {
                        let rec = st.audit.append(
                            "docker.stop_watching",
                            report["generation"].as_str().unwrap_or(""),
                            actor,
                            &now,
                            json!({"stopped":true}),
                        );
                        match svc.store.lock().expect("store").insert_audit(
                            rec["id"].as_str().unwrap_or(""),
                            &now,
                            &rec,
                        ) {
                            Ok(()) => Ok(report),
                            Err(e) => Err(crate::writeapi::WriteError {
                                message: format!(
                                    "Docker watcher stopped but its audit record failed: {e}"
                                ),
                                code: "INTERNAL",
                                step: None,
                            }),
                        }
                    }
                    Err(e) => Err(crate::writeapi::WriteError {
                        message: e,
                        code: "SERVICE_ERROR",
                        step: None,
                    }),
                }
            }
        }
        "docker.reconcile" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may reconcile Docker inventory".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let result = {
                    let guard = svc.store.lock().expect("store");
                    let module = guard.module("docker.inventory");
                    let gap = params["gap_detected"].as_bool().unwrap_or(false);
                    if let Some(socket) = svc.docker_socket.as_deref() {
                        crate::docker_recovery::reconcile_with_socket(&module, socket, gap, &now)
                    } else {
                        crate::docker_recovery::reconcile(&module, gap, &now)
                    }
                };
                match result {
                    Ok(report) => {
                        let rec=st.audit.append("docker.reconcile",report["generation"].as_str().unwrap_or(""),actor,&now,json!({"status":report["status"],"uncertain":report["uncertain"],"gap_detected":report["gap_detected"],"counts":report["counts"]}));
                        match svc.store.lock().expect("store").insert_audit(rec["id"].as_str().unwrap_or(""),&now,&rec){Ok(())=>Ok(report),Err(e)=>Err(crate::writeapi::WriteError{message:format!("Docker inventory was stored but its audit record failed: {e}. Inspect Docker status."),code:"INTERNAL",step:None})}
                    }
                    Err(e) => Err(crate::writeapi::WriteError {
                        message: e,
                        code: "SERVICE_ERROR",
                        step: None,
                    }),
                }
            }
        }
        "file.baseline.reconcile" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may reconcile the file baseline".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let roots = params["roots"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                let gap = params["gap_detected"].as_bool().unwrap_or(false);
                let result = {
                    let guard = svc.store.lock().expect("store");
                    crate::file_recovery::reconcile(
                        &guard.module("file.baseline"),
                        &roots,
                        gap,
                        &now,
                    )
                };
                match result {
                    Ok(report) => {
                        let rec=st.audit.append("file.baseline.reconcile",report["generation"].as_str().unwrap_or(""),actor,&now,json!({"status":report["status"],"uncertain":report["uncertain"],"gap_detected":gap,"counts":report["counts"]}));
                        match svc.store.lock().expect("store").insert_audit(rec["id"].as_str().unwrap_or(""),&now,&rec){Ok(())=>Ok(report),Err(e)=>Err(crate::writeapi::WriteError{message:format!("Baseline generation was stored but the audit record failed: {e}. Inspect file baseline status."),code:"INTERNAL",step:None})}
                    }
                    Err(e) => Err(crate::writeapi::WriteError {
                        message: e,
                        code: "INVALID_ARGS",
                        step: None,
                    }),
                }
            }
        }
        "config_check.runs.start" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may save a configuration review".into(),
                    code: "DENIED_BY_ACTOR", step: None,
                })
            } else {
                let saved = crate::config_check::preview_builtin().and_then(|preview| {
                    let guard = svc.store.lock().expect("store");
                    crate::config_check::save_preview(
                        &guard.module("config_check.runs"), &now, preview)
                });
                match saved {
                    Ok(run) => {
                        let rec = st.audit.append("config_check.runs.start",
                            run["id"].as_str().unwrap_or(""), actor, &now,
                            json!({"policy_id":run["policy_id"],
                                "policy_digest":run["policy_digest"],
                                "coverage":run["coverage"],
                                "counts_as_pass":false}));
                        match svc.store.lock().expect("store").insert_audit(
                            rec["id"].as_str().unwrap_or(""), &now, &rec) {
                            Ok(()) => Ok(json!({"run":run})),
                            Err(e) => Err(crate::writeapi::WriteError {
                                message:format!("Configuration review was saved but its audit record failed: {e}. Inspect saved runs before retrying."),
                                code:"OUTCOME_UNKNOWN", step:None}),
                        }
                    }
                    Err(message) => Err(crate::writeapi::WriteError {
                        message, code:"SERVICE_ERROR", step:None,
                    }),
                }
            }
        }
        "vulnerability.evaluations.start" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may start a vulnerability evaluation".into(),
                    code: "DENIED_BY_ACTOR", step: None,
                })
            } else {
                let created = {
                    let guard = svc.store.lock().expect("store");
                    let jobs = crate::assessment_jobs::list(&guard.module("assessment.jobs"));
                    jobs.and_then(|jobs| {
                        let job = jobs.iter().find(|job| job["kind"] == "package_inventory")
                            .ok_or("No installed-package review is available")?;
                        let package_id = job["id"].as_str().ok_or("Package job ID is missing")?;
                        crate::assessment_jobs::completed_source(
                            &guard.module("assessment.jobs"), package_id, "package_inventory")?;
                        let feed = crate::content_generations::active_kind(
                            &guard.module("content.generations"), "vulnerability_feed")?
                            .ok_or("No vulnerability feed is active")?;
                        crate::vulnerability_evaluation::start(
                            &guard.module("vulnerability.evaluations"), &now, package_id,
                            feed["generation"].as_str().unwrap_or(""),
                            feed["trust"].as_str().unwrap_or("unknown"))
                    })
                };
                match created {
                    Ok(evaluation) => {
                        let evaluation_id = evaluation["id"].as_str().unwrap_or("");
                        let rec = st.audit.append("vulnerability.evaluations.start",
                            evaluation_id, actor, &now, json!({
                                "package_job_id":evaluation["package_job_id"],
                                "feed_generation":evaluation["feed_generation"],
                                "trust":evaluation["trust"]}));
                        match svc.store.lock().expect("store").insert_audit(
                            rec["id"].as_str().unwrap_or(""), &now, &rec) {
                            Ok(()) => Ok(json!({"evaluation":evaluation})),
                            Err(e) => Err(crate::writeapi::WriteError {
                                message:format!("Evaluation {evaluation_id} was saved but its audit record failed: {e}. Inspect vulnerability reviews before retrying."),
                                code:"OUTCOME_UNKNOWN", step:None}),
                        }
                    }
                    Err(message) => Err(crate::writeapi::WriteError {
                        code: if message.contains("At most") || message.contains("limit") {"RATE_LIMITED"} else {"INVALID_ARGS"},
                        message, step:None,
                    }),
                }
            }
        }
        "assessment.jobs.start" => {
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may admit an inventory scan".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                let kind = params["kind"].as_str().unwrap_or("process_inventory");
                let tree = (kind == "process_inventory").then(|| process_tree_snapshot(&svc.agent_id));
                fn flatten(nodes: &[Value], out: &mut Vec<Value>) {
                    for n in nodes {
                        if out.len() >= crate::assessment_jobs::MAX_ITEMS {
                            return;
                        }
                        let mut item = n.clone();
                        if let Some(o) = item.as_object_mut() {
                            o.remove("children");
                        }
                        out.push(item);
                        if let Some(children) = n["children"].as_array() {
                            flatten(children, out);
                        }
                    }
                }
                let mut items = Vec::new();
                let (complete, observed_at, source_reason, skipped) = if let Some(tree) = &tree {
                    if let Some(nodes) = tree["items"].as_array() { flatten(nodes, &mut items); }
                    let inventory = &tree["inventory"];
                    (inventory["completeness"] == "complete"
                        && tree["process_count"].as_u64() == Some(items.len() as u64),
                        inventory["observed_at"].as_str().unwrap_or(&now).to_owned(),
                        None, inventory["skipped_unreadable"].as_u64().unwrap_or(0) as usize)
                } else {
                    let report = crate::package_inventory::collect(
                        std::path::Path::new("/etc/os-release"),
                        std::path::Path::new("/var/lib/dpkg/status"));
                    items = report.items;
                    (report.complete, now.clone(), report.reason, report.skipped)
                };
                let created = {
                    let store_guard = svc.store.lock().expect("store");
                    crate::assessment_jobs::start_kind(
                        &store_guard.module("assessment.jobs"),
                        &now,
                        &items,
                        complete,
                        &observed_at,
                        kind,
                        source_reason.as_deref(),
                        skipped,
                    )
                };
                match created {
                    Ok(job) => {
                        let job_id = job["id"].as_str().unwrap_or("");
                        let rec=st.audit.append("assessment.jobs.start",job_id,actor,&now,json!({"kind":kind,"item_count":items.len(),"source_completeness":if complete {"complete"} else {"incomplete"},"source_reason":source_reason,"skipped_source_items":skipped}));
                        match svc.store.lock().expect("store").insert_audit(rec["id"].as_str().unwrap_or(""),&now,&rec) {
                            Ok(()) => Ok(json!({"job":job})),
                            Err(e) => Err(crate::writeapi::WriteError { message: format!("Scan job {job_id} was admitted, but its audit record could not be persisted: {e}. Inspect scan jobs before taking further action."), code: "INTERNAL", step: None }),
                        }
                    }
                    Err(message) => Err(crate::writeapi::WriteError {
                        message,
                        code: "RATE_LIMITED",
                        step: None,
                    }),
                }
            }
        }
        "terminal.session" => crate::native_terminal::session(&mut st, actor, params, &now),
        "terminal.run" => crate::writeapi::run_manual_command(&mut st, actor, params, &now),
        "actions.plan" => crate::writeapi::create_with_before_run(
            &mut st, actor, params, &now, &mut dests, |plan_id| {
                begin_action_intent(svc, plan_id, Some("__plan_auto__"), &now)?;
                journal_identity = Some((plan_id.to_owned(), Some("__plan_auto__".into())));
                Ok(())
            },
        ),
        "actions.confirm" => crate::writeapi::confirm(&mut st, actor, params, &now, &mut dests),
        "actions.cancel" => crate::writeapi::cancel(&mut st, actor, params, &now),
        "actions.retry_step" | "actions.skip_step" => {
            crate::writeapi::step_control_with_before_run(
                &mut st, actor, method, params, &now, &mut dests, |plan_id, step_id| {
                    begin_action_intent(svc, plan_id, Some(step_id), &now)?;
                    journal_identity = Some((plan_id.to_owned(), Some(step_id.to_owned())));
                    Ok(())
                },
            )
        }
        "actions.get" => crate::writeapi::get(&mut st, params),
        "actions.list" => {
            let mut items = crate::writeapi::list(&st);
            let guard = svc.store.lock().expect("store");
            match crate::action_reconciliation::list(&guard.module("action.reconciliation")) {
                Ok(rows) => items["reconciliation"] = json!(rows),
                Err(e) => items["reconciliation_error"] = json!(e),
            }
            Ok(items)
        }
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
            if actor_kind(actor) != "human" {
                Err(crate::writeapi::WriteError {
                    message: "Only a local human may label training data".into(),
                    code: "DENIED_BY_ACTOR",
                    step: None,
                })
            } else {
                match crate::workspace::execute(&st.workspace, "ml.set_label", params, actor, false)
                {
                    Ok(v) => {
                        st.audit.append(
                            "ml.set_label",
                            "",
                            actor,
                            &now,
                            crate::workspace::clean(params),
                        );
                        Ok(v)
                    }
                    Err(message) => Err(crate::writeapi::WriteError {
                        message,
                        code: "INVALID_ARGS",
                        step: None,
                    }),
                }
            }
        }
        other => Err(crate::writeapi::WriteError {
            message: format!("{other} is not an actions method"),
            code: "NOT_FOUND",
            step: None,
        }),
    };
    p.destinations = dests;
    if let Some((plan_id, step_id)) = journal_identity {
        // This seam is a no-op in production. Tests can model a process death
        // after the executor returns but before the journal records its result.
        after_apply_before_record(&r, &p, &st);
        let guard = svc.store.lock().expect("store");
        if let Err(storage_error) = crate::action_reconciliation::finish(
            &guard.module("action.reconciliation"),
            &plan_id,
            step_id.as_deref(),
            &now,
            &r,
        ) {
            return outcome_record_failure(id, &storage_error);
        }
    }

    match r {
        Ok(v) => ok(id, v),
        Err(e) => write_error_response(id, e),
    }
}

fn outcome_record_failure(id: Value, storage_error: &str) -> Value {
    err(
        id,
        -32000,
        &format!(
            "The action ran, but its outcome could not be recorded: {storage_error}. Inspect action reconciliation and current system state before any further action."
        ),
        "OUTCOME_UNKNOWN",
    )
}

fn write_error_response(id: Value, e: crate::writeapi::WriteError) -> Value {
    // The data code carries the meaning; the numeric code follows the
    // shape tool-api.md already uses for each.
    let num = match e.code {
        "INVALID_ARGS" => -32602,
        "NOT_FOUND" => -32601,
        _ => -32000,
    };
    let mut response = err(id, num, &e.message, e.code);
    if let Some(step) = e.step {
        // Keep typed outcome and retry fields while naming the step to fix.
        response["error"]["data"]["step"] = json!(step);
    }
    response
}

fn err(id: Value, code: i64, message: &str, data_code: &str) -> Value {
    // Keep the stable JSON-RPC and data.code values while helping clients avoid
    // replaying an uncertain write. Only explicit rate limiting is retryable.
    let (outcome, retryable, retry) = match data_code {
        "RATE_LIMITED" => ("not_admitted", true, "after_backoff"),
        "OUTCOME_UNKNOWN" => ("unknown", false, "inspect_state"),
        "TIMEOUT" | "INTERNAL" | "TRANSPORT" | "SERVICE_ERROR" => {
            ("unknown", false, "inspect_state")
        }
        "MODULE_FAILED" => ("failed", false, "never"),
        _ => ("not_admitted", false, "never"),
    };
    json!({"jsonrpc":"2.0","id":id,
    "error":{"code":code,"message":message,"data":{
        "code":data_code,"outcome":outcome,"retryable":retryable,"retry":retry
    }}})
}

fn ok(id: Value, result: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":result})
}
/// Return one complete response envelope with a generation that is monotonic
/// for this Agent runtime. A new runtime nonce prevents a restart from
/// reusing an earlier generation when the sequence resets.
fn process_tree_snapshot(agent_id: &str) -> Value {
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    static RUNTIME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let runtime = RUNTIME
        .get_or_init(|| format!("{}:{}", std::process::id(), crate::normalize::now_rfc3339()));
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed) + 1;
    let mut tree = crate::proctree::tree(std::path::Path::new("/proc"));
    tree["inventory"] = json!({
        "generation": format!("{agent_id}:{runtime}:{sequence}"),
        "sequence": sequence,
        "observed_at": tree["observed_at"],
        "completeness": if tree["complete"].as_bool() == Some(true) { "complete" } else { "incomplete" },
        "skipped_unreadable": tree["skipped_unreadable"],
        "item_count": tree["process_count"],
    });
    tree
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
    bind_group(path, "symbiot")
}

pub fn bind_group(path: &Path, group: &str) -> std::io::Result<(UnixListener, Option<String>)> {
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
    if let Some(w) = set_socket_group(path, group) {
        warnings.push(w);
    }
    if let Some(w) = open_socket_directory(path, group) {
        warnings.push(w);
    }
    Ok((
        l,
        if warnings.is_empty() {
            None
        } else {
            Some(warnings.join("; "))
        },
    ))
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
        return Some(format!(
            "group {group} does not exist, so {} was left alone",
            dir.display()
        ));
    };
    let c = std::ffi::CString::new(dir.as_os_str().as_encoded_bytes()).ok()?;
    // SAFETY: the pointer is valid for the duration of the call. u32::MAX is
    // -1, meaning "leave the owner alone".
    if unsafe { chown(c.as_ptr() as *const i8, u32::MAX, gid) } != 0 {
        let err = std::io::Error::last_os_error();
        return Some(format!(
            "chown of {} to group {group} failed: {err}",
            dir.display()
        ));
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
        Self {
            services: Arc::new(services),
            clients: Arc::new(AtomicUsize::new(0)),
        }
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
                    err(
                        Value::Null,
                        -32000,
                        &format!("at most {MAX_CLIENTS} concurrent clients"),
                        "RATE_LIMITED"
                    )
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
                        err(
                            Value::Null,
                            -32000,
                            "not root and not in group symbiot",
                            "NOT_AUTHENTICATED"
                        )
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

enum Frame {
    Complete(Vec<u8>),
    Eof,
    TooLarge,
}

// A JSON-RPC frame is committed only by its newline. Stop accumulating at
// MAX_MSG instead of letting BufRead::lines allocate an unbounded line.
fn read_frame<R: BufRead>(reader: &mut R) -> std::io::Result<Frame> {
    let mut frame = Vec::new();
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(Frame::Eof); // discard an unterminated request
        }
        let newline = available.iter().position(|&byte| byte == b'\n');
        let content_len = newline.unwrap_or(available.len());
        if frame.len() + content_len > MAX_MSG {
            return Ok(Frame::TooLarge);
        }
        frame.extend_from_slice(&available[..content_len]);
        reader.consume(content_len + usize::from(newline.is_some()));
        if newline.is_some() {
            return Ok(Frame::Complete(frame));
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
    let mut reader = BufReader::new(stream);
    loop {
        let line = match read_frame(&mut reader) {
            Ok(Frame::Complete(line)) => line,
            Ok(Frame::Eof) | Err(_) => break,
            Ok(Frame::TooLarge) => {
                let _ = send(&w, &err(Value::Null, -32600, "message exceeds 4 MB", "INVALID_ARGS"));
                break;
            }
        };
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        let req: Value = match serde_json::from_slice(&line) {
            Ok(v) => v,
            Err(e) => {
                let _ = send(
                    &w,
                    &err(
                        Value::Null,
                        -32700,
                        &format!("parse error: {e}"),
                        "INVALID_ARGS",
                    ),
                );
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
            answer!(err(
                id,
                -32000,
                "system.hello must come first",
                "NOT_AUTHENTICATED"
            ));
        }

        // Bind direct execution to hello; an operator cannot elevate its
        // identity alongside a command or by repeating hello.
        if hello
            && matches!(
                method,
                "terminal.run" | "terminal.session" | "actions.confirm" | "system.hello"
            )
            && params["actor"]
                .as_str()
                .is_some_and(|a| Some(a) != connection_actor.as_deref())
        {
            answer!(err(
                id.clone(),
                -32000,
                "The established connection identity cannot be changed for terminal execution",
                "DENIED_BY_ACTOR"
            ));
        }
        // Behaviour 6: a declared actor must be one a local client may claim.
        if let Some(a) = params.get("actor").and_then(|a| a.as_str()) {
            if !LOCAL_ACTORS.contains(&actor_kind(a)) {
                answer!(err(
                    id.clone(),
                    -32000,
                    &format!("a local client may not act as \"{a}\""),
                    "DENIED_BY_ACTOR"
                ));
            }
            actor = Some(a.to_string());
        }

        let t0 = Instant::now();
        let effective_actor = if matches!(
            method,
            "terminal.run" | "terminal.session" | "actions.confirm"
        ) {
            connection_actor.as_deref()
        } else {
            actor.as_deref()
        };
        let mut reply = dispatch(
            &svc,
            &subs,
            &mut hello,
            effective_actor,
            method,
            &params,
            id.clone(),
        );
        if method == "system.hello" && reply.get("result").is_some() {
            if connection_actor.is_none() {
                connection_actor =
                    Some(actor.clone().unwrap_or_else(|| "copilot:anonymous".into()));
            }
            reply["result"]["viewer_uid"] =
                json!(peer_cred(&w.lock().expect("writer")).ok().map(|c| c.uid));
        }
        svc.health
            .record_latency("proc", t0.elapsed().as_micros() as u64);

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
                return err(
                    id,
                    -32001,
                    &format!("this Agent speaks {PROTOCOL}, client asked for {p}"),
                    "PROTOCOL_VERSION",
                );
            }
            *hello = true;
            ok(
                id,
                json!({
                    "protocol": PROTOCOL,
                    "agent": {"id": svc.agent_id, "hostname": svc.hostname,
                              "version": svc.version, "platform": "linux"},
                    "role": "owner",
                    "features": ["subscriptions"],
                    "remote_operator_enabled": false
                }),
            )
        }
        "system.ping" => ok(id, json!({"pong": true})),
        "system.status" => {
            let mut status = svc.health.status();
            status["platform"] = json!("linux");
            let st = svc.write.lock().expect("write");
            status["geo"] = crate::geo::status();
            status["capabilities"] = crate::capabilities::report();
            status["active_profile"] = json!(st.profiles.active_name());
            let w = st.workspace.lock().expect("workspace");
            status["geo"]["home"] = w.data["geo_home"].clone();
            status["deep_inspection"] = json!({"enabled":w.proxy.is_some(),"tls_interception":false,"scope":"explicit_proxy"});
            ok(id, status)
        }
        "tools.list" => ok(
            id,
            json!({"tools": svc.registry.list(actor.map(actor_kind), false)}),
        ),
        "tools.call" => {
            let name = params["tool"].as_str().unwrap_or("");
            let Some(d) = svc.registry.get(name) else {
                return err(id, -32601, &format!("no tool {name}"), "NOT_FOUND");
            };
            let args = params.get("args").cloned().unwrap_or(json!({}));
            if d["effect"] == "read"
                && !d["actors"].as_array().is_some_and(|a| {
                    a.iter()
                        .any(|v| v.as_str() == Some(actor.map(actor_kind).unwrap_or("copilot")))
                })
            {
                return err(
                    id,
                    -32000,
                    "This actor cannot read this resource",
                    "DENIED_BY_ACTOR",
                );
            }
            // tool-registry behaviour 2: validate before dispatch.
            if let Err(e) = validate_args(&d["input_schema"], &args, "") {
                return err(id, -32602, &e, "INVALID_ARGS");
            }
            // Behaviour 5: read tools go straight through; write and
            // destructive calls without a plan are NEEDS_PLAN.
            match d["effect"].as_str() {
                Some("write")
                    if name == "docker.reconcile"
                        || name == "file.baseline.reconcile"
                        || name == "docker.stop_watching"
                        || name == "file.baseline.stop_watching"
                        || name == "assessment.jobs.start"
                        || name == "vulnerability.evaluations.start"
                        || name == "config_check.runs.start"
                        || name == "content.import"
                        || name == "lookups.update" =>
                {
                    write_call(svc, actor, name, &args, id)
                }
                Some("read") => call_read(svc, name, &args, id),
                _ if name == "ml.set_label" => write_call(svc, actor, "ml.set_label", &args, id),
                _ if params.get("plan").is_none() => err(
                    id,
                    -32000,
                    &format!(
                        "{name} is a {} tool and needs a plan",
                        d["effect"].as_str().unwrap_or("write")
                    ),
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
        "actions.plan"
        | "actions.confirm"
        | "actions.cancel"
        | "actions.retry_step"
        | "actions.skip_step"
        | "actions.get"
        | "actions.list"
        | "audit.query"
        | "alerts.query"
        | "alerts.get"
        | "alerts.set_status"
        | "ml.set_label"
        | "terminal.run"
        | "terminal.session"
        | "assessment.jobs.start"
        | "vulnerability.evaluations.start"
        | "config_check.runs.start"
        | "file.baseline.reconcile"
        | "docker.reconcile"
        | "file.baseline.stop_watching"
        | "docker.stop_watching" => write_call(svc, actor, method, params, id),
        "events.query" => {
            let limit = params["limit"].as_u64().unwrap_or(200);
            if limit == 0 || limit > 1000 {
                return err(
                    id,
                    -32602,
                    "limit must be 1..1000 (tool-api.md §3)",
                    "INVALID_ARGS",
                );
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
                .map(|c| {
                    json!({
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
                    })
                })
                .collect();
            ok(
                id,
                json!({
                    "items": items,
                    // Said out loud, because an empty list has two very different
                    // meanings and only one of them is true here.
                    "note": "pairing needs TLS, which this build does not have, and \
                             the list is held in memory and does not survive a restart",
                }),
            )
        }
        "system_map.get_process_tree" => ok(id, process_tree_snapshot(&svc.agent_id)),
        other => err(
            id,
            -32601,
            &format!("{other} is not implemented in this build"),
            "NOT_FOUND",
        ),
    }
}

/// The read tools increment 0 serves.
fn call_read(svc: &Arc<Services>, name: &str, args: &Value, id: Value) -> Value {
    use crate::destinations::{to_json, Table, Verdict};
    match name {
        "system.modules" => ok(id, json!({"modules": svc.health.status()["modules"]})),
        "lookups.list" => {
            let write = svc.write.lock().expect("write");
            let mut summary = write.lookup_catalog.summary();
            summary["available"] = json!(write.lookup_error.is_none());
            summary["error"] = json!(write.lookup_error);
            ok(id, summary)
        }

        "rules.replay" => {
            let limit = args["limit"]
                .as_u64()
                .unwrap_or(100)
                .clamp(1, crate::replay::MAX_EVENTS);
            let source = {
                match svc.store.lock().expect("store").query_bounded(
                    limit + 1,
                    0,
                    crate::replay::MAX_INPUT_BYTES,
                ) {
                    Ok((mut events, truncated)) => {
                        let more = events.len() as u64 > limit;
                        events.truncate(limit as usize);
                        (events, truncated || more)
                    }
                    Err(e) => return err(id, -32000, &e.to_string(), "SERVICE_ERROR"),
                }
            };
            let mut result = {
                let write = svc.write.lock().expect("write");
                if write.rules.enabled_count() > crate::replay::MAX_RULES {
                    return err(
                        id,
                        -32000,
                        "The active ruleset exceeds the replay rule limit",
                        "RESOURCE_LIMIT",
                    );
                }
                let requested_revision = if args.get("list_revision").is_some() {
                    match args["list_revision"].as_u64() {
                        Some(value) => value,
                        None => return err(id, -32602, "List revision must be a non-negative integer", "INVALID_ARGS"),
                    }
                } else { write.lookup_catalog.revision };
                let Some(catalog) = write.lookup_catalog.at_revision(requested_revision) else {
                    return err(id, -32602, "Requested lookup revision is no longer retained", "INVALID_ARGS");
                };
                let lists = if requested_revision == write.lookup_catalog.revision { None } else { Some(catalog.service()) };
                let lookup = lists.as_ref().map_or(&write.lookups, |service| service);
                let mut result = crate::replay::replay_with_lists(&source.0, source.1, &write.rules, lookup, Some(&catalog.digest()), &svc.agent_id);
                result["list_revision"] = json!(requested_revision);
                result
            };
            let content_matches = match crate::content_generations::preview_ioc_matches(
                &svc.store
                    .lock()
                    .expect("store")
                    .module("content.generations"),
                &source.0,
            ) {
                Ok(value) => value,
                Err(error) => return err(id, -32000, &error, "SERVICE_ERROR"),
            };
            result["content_matches"] = content_matches;
            ok(id, result)
        }
        "content.status" => {
            let verification_available = !svc.write.lock().expect("write").content_trust_keys.is_empty();
            match crate::content_generations::status(
                &svc.store.lock().expect("store").module("content.generations"),
            ) {
                Ok(mut v) => { v["verification_available"] = json!(verification_available); ok(id, v) },
                Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
            }
        },
        "config_check.runs.list" => match crate::config_check::saved_runs(
            &svc.store.lock().expect("store").module("config_check.runs")) {
            Ok(runs) => ok(id, json!({"runs":runs})),
            Err(error) => err(id, -32000, &error, "SERVICE_ERROR"),
        },
        "config_check.preview" => match crate::config_check::preview_builtin() {
            Ok(result) => ok(id, result),
            Err(error) => err(id, -32000, &error, "SERVICE_ERROR"),
        },
        "vulnerability.preview" => {
            // Capture a consistent saved job/feed pair, then release the store lock
            // before invoking bounded dpkg subprocesses. Other Agent requests must
            // not wait behind advisory version comparisons.
            let (job_id, source, packages, manifest) = {
                let guard = svc.store.lock().expect("store");
                let jobs = match crate::assessment_jobs::list(&guard.module("assessment.jobs")) {
                    Ok(jobs) => jobs,
                    Err(e) => return err(id, -32000, &e, "SERVICE_ERROR"),
                };
                let Some(job) = jobs.iter().find(|job| job["kind"] == "package_inventory") else {
                    return ok(id, json!({"available":false,"coverage":"unavailable",
                        "reason":"Start an installed-package review before comparing advisories.",
                        "findings":[],"counts_as_pass":false}));
                };
                let job_id = job["id"].as_str().unwrap_or("").to_owned();
                let (source, packages) = match crate::assessment_jobs::completed_source(
                    &guard.module("assessment.jobs"), &job_id, "package_inventory") {
                    Ok(value) => value,
                    Err(e) => return ok(id, json!({"available":false,"coverage":"incomplete",
                        "reason":e,"package_job_id":job_id,"findings":[],"counts_as_pass":false})),
                };
                let manifest = match crate::content_generations::active_kind(
                    &guard.module("content.generations"), "vulnerability_feed") {
                    Ok(Some(value)) => value,
                    Ok(None) => return ok(id, json!({"available":false,"coverage":"unavailable",
                        "reason":"Import a vulnerability feed before comparing packages.",
                        "package_job_id":job_id,"findings":[],"counts_as_pass":false})),
                    Err(e) => return err(id, -32000, &e, "SERVICE_ERROR"),
                };
                (job_id, source, packages, manifest)
            };
            match crate::vulnerability_preview::preview(&packages, &manifest) {
                Ok(mut result) => {
                    let as_of = chrono::Utc::now();
                    result["package_job_id"] = json!(job_id);
                    result["package_observed_at"] = source["observed_at"].clone();
                    result["package_freshness"] = crate::assessment_freshness::classify(
                        source["observed_at"].as_str(),
                        crate::assessment_freshness::INVENTORY_MAX_AGE_SECS, as_of);
                    result["content_freshness"] = crate::assessment_freshness::classify(
                        manifest["generated_at"].as_str(),
                        crate::assessment_freshness::VULNERABILITY_MAX_AGE_SECS, as_of);
                    ok(id, result)
                }
                Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
            }
        },
        "vulnerability.evaluations.list" => match crate::vulnerability_evaluation::list(
            &svc.store.lock().expect("store").module("vulnerability.evaluations")) {
            Ok(evaluations) => ok(id, json!({"evaluations":evaluations})),
            Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
        },
        "vulnerability.evaluations.get" => {
            let evaluation_id = args["id"].as_str().unwrap_or("");
            match crate::vulnerability_evaluation::advance(&svc.store, evaluation_id,
                &crate::normalize::now_rfc3339()) {
                Ok(evaluation) => ok(id, json!({"evaluation":evaluation})),
                Err(e) if e == "Vulnerability evaluation not found" =>
                    err(id, -32601, &e, "NOT_FOUND"),
                Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
            }
        },
        "assessment.jobs.list" => match crate::assessment_jobs::list(
            &svc.store.lock().expect("store").module("assessment.jobs"),
        ) {
            Ok(jobs) => ok(id, json!({"jobs": jobs})),
            Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
        },
        "docker.status" => match crate::docker_recovery::status(
            &svc.store.lock().expect("store").module("docker.inventory"),
        ) {
            Ok(v) => ok(id, v),
            Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
        },
        "file.baseline.status" => match crate::file_recovery::status(
            &svc.store.lock().expect("store").module("file.baseline"),
        ) {
            Ok(v) => ok(id, v),
            Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
        },
        "assessment.status" => {
            let guard = svc.store.lock().expect("store");
            match crate::assessment_jobs::list(&guard.module("assessment.jobs")) {
                Ok(jobs) => {
                    let latest = jobs.iter().find(|job| job["kind"] == "process_inventory").cloned().unwrap_or(Value::Null);
                    let latest_packages = jobs.iter().find(|job| job["kind"] == "package_inventory").cloned().unwrap_or(Value::Null);
                    let as_of = chrono::Utc::now();
                    let inventory_age = crate::assessment_freshness::classify(
                        latest["observed_at"].as_str(),
                        crate::assessment_freshness::INVENTORY_MAX_AGE_SECS,
                        as_of,
                    );
                    let inventory_source_intact = latest["state"] != "completed" ||
                        crate::assessment_jobs::completed_source_intact(&guard.module("assessment.jobs"),
                            latest["id"].as_str().unwrap_or(""), "process_inventory").is_ok();
                    let inventory_freshness = if latest.is_null() { "unavailable" }
                        else if !inventory_source_intact || latest["state"] == "failed" || latest["source_completeness"] == "incomplete"
                            || latest["result_completeness"] == "incomplete" { "incomplete" }
                        else if latest["state"] == "completed" {
                            match inventory_age["state"].as_str() {
                                Some("current") => "complete",
                                Some("stale") => "stale",
                                _ => "unknown",
                            }
                        } else { "in_progress" };
                    let content =
                        crate::content_generations::status_kind(
                            &guard.module("content.generations"), "vulnerability_feed"
                        ).unwrap_or_else(|_| json!({"available":false,"trust":"unknown"}));
                    let has_vulnerability_feed =
                        content["available"] == true && content["kind"] == "vulnerability_feed";
                    let content_age = crate::assessment_freshness::classify(
                        content["generated_at"].as_str(),
                        crate::assessment_freshness::VULNERABILITY_MAX_AGE_SECS,
                        as_of,
                    );
                    let package_age = crate::assessment_freshness::classify(
                        latest_packages["observed_at"].as_str(),
                        crate::assessment_freshness::INVENTORY_MAX_AGE_SECS, as_of);
                    let package_source_intact = latest_packages["state"] != "completed" ||
                        crate::assessment_jobs::completed_source_intact(&guard.module("assessment.jobs"),
                            latest_packages["id"].as_str().unwrap_or(""), "package_inventory").is_ok();
                    let package_freshness = if latest_packages.is_null() { "unavailable" }
                        else if !package_source_intact || latest_packages["state"] == "failed"
                            || latest_packages["source_completeness"] == "incomplete"
                            || latest_packages["result_completeness"] == "incomplete" { "incomplete" }
                        else if latest_packages["state"] == "completed" {
                            match package_age["state"].as_str() {
                                Some("current") => "complete", Some("stale") => "stale", _ => "unknown"
                            }
                        } else { "in_progress" };
                    let config_runs = match crate::config_check::saved_runs(
                        &guard.module("config_check.runs")) {
                        Ok(rows) => rows,
                        Err(e) => return err(id, -32000, &e, "SERVICE_ERROR"),
                    };
                    let latest_config_run = config_runs.first().cloned().unwrap_or(Value::Null);
                    let evaluations = match crate::vulnerability_evaluation::list(
                        &guard.module("vulnerability.evaluations")) {
                        Ok(rows) => rows,
                        Err(e) => return err(id, -32000, &e, "SERVICE_ERROR"),
                    };
                    let latest_evaluation = evaluations.first().cloned().unwrap_or(Value::Null);
                    let evaluation_sources_match = !latest_evaluation.is_null()
                        && latest_evaluation["package_job_id"] == latest_packages["id"]
                        && latest_evaluation["feed_generation"] == content["generation"];
                    let evaluation_current = evaluation_sources_match
                        && latest_evaluation["state"] == "completed"
                        && package_freshness == "complete"
                        && content_age["state"] == "current";
                    let evaluated_status = if evaluation_current {
                        latest_evaluation["status"].as_str().unwrap_or("unknown")
                    } else { "unknown" };
                    let consumed = evaluation_sources_match
                        && (latest_evaluation["state"] == "completed"
                            || latest_evaluation["state"] == "incomplete");
                    let vulnerability_content = json!({
                        "available": has_vulnerability_feed,
                        "generation": if has_vulnerability_feed { content["generation"].clone() } else { Value::Null },
                        "trust": if has_vulnerability_feed { content["trust"].clone() } else { json!("none") },
                        "entry_count": if has_vulnerability_feed { content["entry_count"].clone() } else { Value::Null },
                        "generated_at": if has_vulnerability_feed { content["generated_at"].clone() } else { Value::Null },
                        "freshness": if has_vulnerability_feed { content_age } else { json!({"state":"unavailable","age_secs":null}) },
                        "consumed": consumed
                    });
                    let vulnerability_reason = if evaluation_current && evaluated_status == "findings" {
                        "Matching advisories were found in a saved review. Inspect the findings."
                    } else if evaluation_current {
                        "No listed advisories matched the saved review. This is not a passing security check."
                    } else if !latest_evaluation.is_null() && latest_evaluation["state"] == "incomplete" {
                        "The vulnerability review has incomplete or stale evidence. Start a new review after refreshing its sources."
                    } else if !latest_evaluation.is_null() && latest_evaluation["state"] == "failed" {
                        "The vulnerability review failed. Inspect its saved reason before trying again."
                    } else if !latest_evaluation.is_null() && !evaluation_sources_match {
                        "The saved vulnerability review used an older package job or feed generation. Start a new review."
                    } else if !package_source_intact {
                        "Saved package evidence is missing. Start a new installed-package review before evaluating again."
                    } else if has_vulnerability_feed {
                        "A vulnerability feed is available, but no current completed review exists."
                    } else {
                        "No vulnerability assessment content is configured."
                    };
                    ok(id, json!({"available":evaluation_current,"status":if evaluation_current {"partial"} else {"unknown"},
                        "checks":[{"id":"config_check","status":"unknown","reason":if latest_config_run.is_null() {"Only a partial configuration preview is available; the full baseline has not run."} else {"A saved configuration preview exists, but required baseline domains and a complete run are still missing."},"counts_as_pass":false},
                            {"id":"vulnerability_check","status":evaluated_status,"reason":vulnerability_reason,"counts_as_pass":false}],
                        "vulnerability_content":vulnerability_content,
                        "vulnerability_evaluation":{"latest":latest_evaluation,"current":evaluation_current,"counts_as_pass":false},
                        "configuration_review":{"latest":latest_config_run,"current":false,"counts_as_pass":false},
                        "inventory":{"job":latest,"freshness":inventory_freshness,"source_age":inventory_age,"counts_as_pass":false},
                        "package_inventory":{"job":latest_packages,"freshness":package_freshness,"source_age":package_age,"counts_as_pass":false}}))
                }
                Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
            }
        }
        "assessment.jobs.get" => {
            let job_id = args["id"].as_str().unwrap_or("");
            match crate::assessment_jobs::get(
                &svc.store.lock().expect("store").module("assessment.jobs"),
                job_id,
            ) {
                Ok(Some(job)) => ok(id, json!({"job": job})),
                Ok(None) => err(id, -32601, "Scan job not found", "NOT_FOUND"),
                Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
            }
        }
        "system.capabilities" => ok(id, crate::capabilities::report()),
        "geo.status" => {
            let mut status = crate::geo::status();
            let st = svc.write.lock().expect("write");
            status["home"] = st.workspace.lock().expect("workspace").data["geo_home"].clone();
            ok(id, status)
        }
        "geo.lookup" => {
            if args["ip"]
                .as_str()
                .and_then(|ip| ip.parse::<std::net::IpAddr>().ok())
                .is_none()
            {
                return err(id, -32602, "A valid IP address is required", "INVALID_ARGS");
            }
            let mut record = json!({"ip":args["ip"],"geo":{}});
            crate::geo::enrich(&mut record);
            ok(id, record)
        }
        "config.preview" => {
            let section = args["section"].as_str().unwrap_or("");
            let generation = args["generation"].as_str().unwrap_or("");
            let changes = &args["changes"];
            let st = svc.write.lock().expect("write");
            match crate::config::preview(section, &st.effective_config, generation, changes) {
                Ok(v) => ok(id, v),
                Err(e) => err(id, -32602, &e, "INVALID_ARGS"),
            }
        }
        "config.get" => {
            let section = args["section"].as_str().unwrap_or("capture");
            let st = svc.write.lock().expect("write");
            match st.effective_config.get(section) {
                Some(values) => ok(
                    id,
                    json!({"section":section,"values":values,"origins":st.effective_config["origins"][section],"generation":st.effective_config["generation"]}),
                ),
                None => err(
                    id,
                    -32602,
                    "Unknown or unavailable configuration section",
                    "INVALID_ARGS",
                ),
            }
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
                    None => {
                        return err(
                            id,
                            -32602,
                            &format!("verdict \"{s}\" is not ok|watch|flagged"),
                            "INVALID_ARGS",
                        )
                    }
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
                Some(r) => ok(
                    id,
                    json!({"destination": to_json(r, p.destinations.verdict(&key))}),
                ),
                None => err(id, -32601, &format!("no destination {ip}"), "NOT_FOUND"),
            }
        }
        "network.group_destinations" => {
            let requested: std::collections::HashSet<(u32, u64)> = args["processes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| {
                    Some((
                        u32::try_from(v["pid"].as_u64()?).ok()?,
                        v["start_ms"].as_u64()?,
                    ))
                })
                .collect();
            let p = svc.pipeline.lock().expect("pipeline");
            let rows: Vec<_> = p
                .rollup
                .snapshot(None, None)
                .into_iter()
                .filter(|r| requested.contains(&(r.pid.pid, r.pid.start_ms)))
                .collect();
            let mut ips = std::collections::BTreeSet::new();
            let mut open = 0u64;
            let mut total = 0u64;
            for r in &rows {
                ips.extend(r.dests.iter().cloned());
                open += r.counts.open as u64;
                total += r.counts.total as u64;
            }
            let count = ips.len();
            let items:Vec<_>=ips.into_iter().take(1000).map(|ip|{let key=Table::key_for(&ip);let mut v=p.destinations.get(&key).map(|r|to_json(r,p.destinations.verdict(&key))).unwrap_or(json!({"verdict":null}));v["programs"]=json!(rows.iter().filter(|r|r.dests.contains(&ip)).map(|r|json!({"pid":r.pid.pid,"start_ms":r.pid.start_ms,"executable":r.exe,"hash":if r.exe_hash.is_empty(){Value::Null}else{json!(r.exe_hash)}})).collect::<Vec<_>>());v["ip"]=json!(ip);v["scope_observed"]=json!(true);crate::geo::enrich(&mut v);v}).collect();
            ok(
                id,
                json!({"items":items,"matched_processes":rows.len(),"requested_processes":requested.len(),"connections":{"open":open,"total":total},"destination_count":count,"truncated":count>1000}),
            )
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
            let items =
                p.rollup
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
                .map(|c| {
                    json!({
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
                    })
                })
                .collect();
            ok(
                id,
                json!({
                    "items": items,
                    // Said out loud, because an empty list has two very different
                    // meanings and only one of them is true here.
                    "note": "pairing needs TLS, which this build does not have, and \
                             the list is held in memory and does not survive a restart",
                }),
            )
        }
        "system_map.get_process_tree" => ok(id, process_tree_snapshot(&svc.agent_id)),
        name if name.starts_with("traffic.")
            || name.starts_with("privacy.")
            || name.starts_with("ml.")
            || name.starts_with("terminal.")
            || name.starts_with("checkpoints.")
            || name.starts_with("canvas.") =>
        {
            let shared = svc.write.lock().expect("write").workspace.clone();
            let w = shared.lock().expect("workspace");
            match w.read(name, args) {
                Ok(v) => ok(id, v),
                Err(e) => err(id, -32000, &e, "SERVICE_ERROR"),
            }
        }
        other => err(
            id,
            -32601,
            &format!("{other} is not implemented in increment 0"),
            "NOT_FOUND",
        ),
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

#[cfg(test)]
mod reliability_error_tests {
    use super::*;

    #[test]
    fn frames_require_newlines_and_enforce_the_limit_before_buffering() {
        let mut incomplete = BufReader::new(std::io::Cursor::new(br#"{"jsonrpc":"2.0"}"#));
        assert!(matches!(read_frame(&mut incomplete).unwrap(), Frame::Eof));
        let mut exact = vec![b'x'; MAX_MSG];
        exact.push(b'\n');
        let mut exact = BufReader::new(std::io::Cursor::new(exact));
        assert!(matches!(read_frame(&mut exact).unwrap(), Frame::Complete(v) if v.len() == MAX_MSG));
        let mut oversized = vec![b'x'; MAX_MSG + 1];
        oversized.push(b'\n');
        let mut oversized = BufReader::new(std::io::Cursor::new(oversized));
        assert!(matches!(read_frame(&mut oversized).unwrap(), Frame::TooLarge));
    }

    #[test]
    fn process_inventory_generation_advances_and_has_freshness_metadata() {
        let a = process_tree_snapshot("agent-test");
        let b = process_tree_snapshot("agent-test");
        assert!(
            a["inventory"]["sequence"].as_u64().unwrap()
                < b["inventory"]["sequence"].as_u64().unwrap()
        );
        assert_ne!(a["inventory"]["generation"], b["inventory"]["generation"]);
        assert!(a["inventory"]["observed_at"].as_str().is_some());
        assert!(matches!(
            a["inventory"]["completeness"].as_str(),
            Some("complete" | "incomplete")
        ));
        assert_eq!(a["inventory"]["item_count"], a["process_count"]);
    }


    #[test]
    fn typed_errors_classify_every_outcome_and_step_errors_keep_retry_guidance() {
        let cases = [
            ("RATE_LIMITED", "not_admitted", true, "after_backoff"),
            ("OUTCOME_UNKNOWN", "unknown", false, "inspect_state"),
            ("TIMEOUT", "unknown", false, "inspect_state"),
            ("INTERNAL", "unknown", false, "inspect_state"),
            ("TRANSPORT", "unknown", false, "inspect_state"),
            ("SERVICE_ERROR", "unknown", false, "inspect_state"),
            ("MODULE_FAILED", "failed", false, "never"),
            ("INVALID_ARGS", "not_admitted", false, "never"),
            ("DENIED_BY_ACTOR", "not_admitted", false, "never"),
            ("NOT_FOUND", "not_admitted", false, "never"),
            ("CONFLICT", "not_admitted", false, "never"),
        ];
        for (index, (code, outcome, retryable, retry)) in cases.into_iter().enumerate() {
            let response = err(json!(index), -32000, "classified", code);
            let data = &response["error"]["data"];
            assert_eq!(data["code"], code);
            assert_eq!(data["outcome"], outcome, "{code}");
            assert_eq!(data["retryable"], retryable, "{code}");
            assert_eq!(data["retry"], retry, "{code}");
        }

        let response = write_error_response(
            json!(99),
            crate::writeapi::WriteError {
                message: "step needs a human".into(),
                code: "DENIED_BY_ACTOR",
                step: Some("s7".into()),
            },
        );
        assert_eq!(response["error"]["data"]["step"], "s7");
        assert_eq!(response["error"]["data"]["outcome"], "not_admitted");
        assert_eq!(response["error"]["data"]["retryable"], false);
        assert_eq!(response["error"]["data"]["retry"], "never");
    }

    fn crash_fixture_services(store: Arc<Mutex<crate::store::EventStore>>) -> Arc<Services> {
        Arc::new(Services {
            registry: ToolRegistry::new(crate::tools::shipped()),
            health: Arc::new(crate::health::Health::new("0.1.0")),
            store,
            agent_id: "crash-test-agent".into(),
            hostname: "crash-test-host".into(),
            version: "0.1.0".into(),
            live: Arc::new(Mutex::new(Vec::new())),
            pipeline: Arc::new(Mutex::new(PipelineState::default())),
            write: Arc::new(Mutex::new(crate::writeapi::WriteState::default())),
            docker_socket: None,
        })
    }

    #[test]
    fn outcome_store_failure_after_confirm_is_unknown_and_blocks_retry() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-action-outcome-write-failure-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"f".repeat(64)).unwrap();
        let store_handle = Arc::new(Mutex::new(store));
        let services = crash_fixture_services(store_handle.clone());
        let plan_id = {
            let mut write = services.write.lock().unwrap();
            let mut destinations = crate::destinations::Table::default();
            let plan = crate::writeapi::create(
                &mut write,
                "human:storage-fixture",
                &json!({"steps":[{"tool":"profiles.set_active","args":{"name":"read-only"}}]}),
                "2026-10-20T10:00:00Z",
                &mut destinations,
            ).unwrap();
            plan["plan"]["id"].as_str().unwrap().to_owned()
        };
        let params = json!({"plan":plan_id});
        let reply = write_call_observed(
            &services,
            Some("human:storage-fixture"),
            "actions.confirm",
            &params,
            json!(41),
            |result, _, state| {
                assert!(result.is_ok());
                assert_eq!(state.profiles.active_name(), "read-only");
                store_handle.lock().unwrap().set_query_only_for_test(true).unwrap();
            },
        );
        assert_eq!(reply["error"]["data"]["code"], "OUTCOME_UNKNOWN");
        assert_eq!(reply["error"]["data"]["retry"], "inspect_state");
        assert!(reply.get("result").is_none());
        store_handle.lock().unwrap().set_query_only_for_test(false).unwrap();
        let journal = store_handle.lock().unwrap();
        let rows = crate::action_reconciliation::list(&journal.module("action.reconciliation")).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["state"], "unknown");
        drop(journal);
        let retry = write_call(&services, Some("human:storage-fixture"), "actions.confirm", &params, json!(42));
        assert_eq!(retry["error"]["data"]["code"], "OUTCOME_UNKNOWN");
        assert_eq!(services.write.lock().unwrap().profiles.active_name(), "read-only");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn automatic_plan_persists_intent_before_effect_and_records_result() {
        let dir = std::env::temp_dir().join(format!("symbiot-auto-plan-journal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"a".repeat(64)).unwrap();
        let store_handle = Arc::new(Mutex::new(store));
        let services = crash_fixture_services(store_handle.clone());
        services.write.lock().unwrap().workspace = Arc::new(Mutex::new(
            crate::workspace::Workspace::open(store_handle.clone(), dir.clone()).unwrap()
        ));
        {
            let mut write = services.write.lock().unwrap();
            write.profiles.save(
                "auto-config", "full-control",
                &[("config_change".into(), crate::profiles::Gate::Auto)],
                "human:auto-fixture",
            ).unwrap();
            write.profiles.set_active("auto-config", "human:auto-fixture").unwrap();
        }
        let params = json!({"steps":[{"tool":"geo.set_home","args":{
            "latitude":1.2,"longitude":30.1,"label":"test home"
        }}]});
        store_handle.lock().unwrap().set_query_only_for_test(true).unwrap();
        let mut preview_params = params.clone();
        preview_params["dry_run"] = json!(true);
        let preview = write_call(&services, Some("human:auto-fixture"), "actions.plan", &preview_params, json!(0));
        assert!(preview.get("result").is_some(), "dry-run must work without a journal write: {preview}");
        assert!(crate::action_reconciliation::list(&store_handle.lock().unwrap().module("action.reconciliation")).unwrap().is_empty());
        assert!(services.write.lock().unwrap().workspace.lock().unwrap().data["geo_home"].is_null());
        let waiting = write_call(&services, Some("human:auto-fixture"), "actions.plan",
            &json!({"steps":[
                {"tool":"profiles.set_active","args":{"name":"read-only"}},
                {"tool":"geo.set_home","args":{"latitude":1.2,"longitude":30.1,"label":"later"}}
            ]}), json!(11));
        assert_eq!(waiting["result"]["ran"].as_array().unwrap().len(), 0);
        assert!(crate::action_reconciliation::list(&store_handle.lock().unwrap().module("action.reconciliation")).unwrap().is_empty());
        let refused = write_call(&services, Some("human:auto-fixture"), "actions.plan", &params, json!(1));
        assert_eq!(refused["error"]["data"]["code"], "SERVICE_ERROR");
        assert!(refused["error"]["message"].as_str().unwrap().contains("no action was run"));
        assert!(services.write.lock().unwrap().workspace.lock().unwrap().data["geo_home"].is_null());
        store_handle.lock().unwrap().set_query_only_for_test(false).unwrap();
        let admitted = write_call(&services, Some("human:auto-fixture"), "actions.plan", &params, json!(2));
        assert_eq!(admitted["result"]["ran"][0]["ok"], true, "{admitted}");
        assert_eq!(services.write.lock().unwrap().workspace.lock().unwrap().data["geo_home"]["label"], "test home");
        let rows = crate::action_reconciliation::list(&store_handle.lock().unwrap().module("action.reconciliation")).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["step_id"], "__plan_auto__");
        assert_eq!(rows[0]["state"], "observed");
        assert_eq!(rows[0]["plan_id"], admitted["result"]["plan"]["id"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn retried_step_has_its_own_durable_outcome() {
        let dir = std::env::temp_dir().join(format!("symbiot-retry-journal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"b".repeat(64)).unwrap();
        let store_handle = Arc::new(Mutex::new(store));
        let services = crash_fixture_services(store_handle.clone());
        services.write.lock().unwrap().workspace = Arc::new(Mutex::new(
            crate::workspace::Workspace::open(store_handle.clone(), dir.clone()).unwrap()
        ));
        {
            let mut write = services.write.lock().unwrap();
            write.profiles.save(
                "auto-config", "full-control",
                &[("config_change".into(), crate::profiles::Gate::Auto)],
                "human:retry-fixture",
            ).unwrap();
            write.profiles.set_active("auto-config", "human:retry-fixture").unwrap();
        }
        let missing = dir.join("missing-geo-database");
        let params = json!({"steps":[{"tool":"geo.configure","args":{"directory":missing}}]});
        let first = write_call(&services, Some("human:retry-fixture"), "actions.plan", &params, json!(1));
        let plan_id = first["result"]["plan"]["id"].as_str().expect("plan id").to_owned();
        assert_eq!(first["result"]["ran"][0]["ok"], false, "{first}");
        let retry = write_call(&services, Some("human:retry-fixture"), "actions.retry_step",
            &json!({"plan":plan_id,"step":"s1"}), json!(2));
        assert!(retry.get("result").is_some(), "{retry}");
        let rows = crate::action_reconciliation::list(&store_handle.lock().unwrap().module("action.reconciliation")).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|row| row["step_id"] == "__plan_auto__" && row["state"] == "observed"));
        assert!(rows.iter().any(|row| row["step_id"] == "s1" && row["state"] == "observed"));
        let _ = std::fs::remove_dir_all(dir);
    }

    const SOCKET_CRASH_DIR_ENV: &str = "SYMBIOT_SOCKET_CRASH_DIR";

    #[test]
    fn action_socket_crash_child_exits_after_executor_before_journal() {
        let Some(dir) = std::env::var_os(SOCKET_CRASH_DIR_ENV) else { return; };
        let dir = std::path::PathBuf::from(dir);
        let key = "c".repeat(64);
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &key).unwrap();
        let store_handle = Arc::new(Mutex::new(store));
        let services = crash_fixture_services(store_handle.clone());
        services.write.lock().unwrap().workspace = Arc::new(Mutex::new(
            crate::workspace::Workspace::open(store_handle, dir.clone()).unwrap()
        ));
        let plan_id = {
            let mut write = services.write.lock().unwrap();
            let mut destinations = crate::destinations::Table::default();
            let plan = crate::writeapi::create(
                &mut write,
                "human:socket-fixture",
                &json!({"steps":[{"tool":"geo.set_home","args":{
                    "latitude":-1.95,"longitude":30.06,"label":"socket crash home"
                }}]}),
                "2026-10-20T10:00:00Z",
                &mut destinations,
            ).unwrap();
            plan["plan"]["id"].as_str().unwrap().to_owned()
        };
        let (listener, _) = bind(&dir.join("agent.sock")).unwrap();
        std::fs::write(dir.join("plan-id"), plan_id).unwrap();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        Server::new(Arc::try_unwrap(services).ok().expect("only the server owns services"))
            .serve(listener, None, Some(unsafe { libc::geteuid() }), stop);
        panic!("the socket confirmation must kill this child at the crash boundary");
    }

    #[test]
    fn server_socket_crash_keeps_uncertain_action_and_refuses_replay_after_restart() {
        use std::io::{BufRead as _, Write as _};
        let dir = std::env::temp_dir().join(format!("symbiot-action-socket-crash-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "toolapi::reliability_error_tests::action_socket_crash_child_exits_after_executor_before_journal",
                "--exact", "--nocapture",
            ])
            .env(SOCKET_CRASH_DIR_ENV, &dir)
            .env("SYMBIOT_SOCKET_CRASH_AFTER_CONFIRM", "1")
            .spawn().unwrap();
        let plan_file = dir.join("plan-id");
        let ready_deadline = Instant::now() + Duration::from_secs(15);
        while !plan_file.exists() && Instant::now() < ready_deadline {
            if let Some(status) = child.try_wait().unwrap() { panic!("child exited before socket was ready: {status}"); }
            std::thread::sleep(Duration::from_millis(20));
        }
        if !plan_file.exists() { let _ = child.kill(); let _ = child.wait(); panic!("child socket never became ready"); }
        let plan_id = std::fs::read_to_string(&plan_file).unwrap();
        let mut socket = UnixStream::connect(dir.join("agent.sock")).unwrap();
        socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut reader = BufReader::new(socket.try_clone().unwrap());
        writeln!(socket, "{}", json!({"jsonrpc":"2.0","id":1,"method":"system.hello","params":{"protocol":"1.0","actor":"human:socket-fixture"}})).unwrap();
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let hello: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(hello["result"]["protocol"], "1.0");
        writeln!(socket, "{}", json!({"jsonrpc":"2.0","id":2,"method":"actions.confirm","params":{"plan":plan_id}})).unwrap();
        line.clear();
        let read = reader.read_line(&mut line);
        assert!(read.is_err() || read.unwrap() == 0, "the crashed server must not claim an outcome: {line}");
        drop(reader); drop(socket);
        let mut status = None;
        for _ in 0..250 {
            if let Some(done) = child.try_wait().unwrap() { status = Some(done); break; }
            std::thread::sleep(Duration::from_millis(20));
        }
        let status = status.unwrap_or_else(|| { let _ = child.kill(); child.wait().unwrap() });
        assert_eq!(status.code(), Some(73), "server must die at the injected post-execution boundary");
        let store = crate::store::EventStore::open(&dir.join("agent.db"), &"c".repeat(64)).unwrap();
        let saved = store.module("desktop").get("state").unwrap().unwrap();
        assert_eq!(saved["geo_home"]["label"], "socket crash home");
        assert_eq!(saved["geo_home"]["latitude"], -1.95);
        let rows = crate::action_reconciliation::list(&store.module("action.reconciliation")).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["state"], "unknown");
        assert_eq!(rows[0]["plan_id"], plan_id);
        let restarted_store = Arc::new(Mutex::new(store));
        let restarted = crash_fixture_services(restarted_store.clone());
        restarted.write.lock().unwrap().workspace = Arc::new(Mutex::new(
            crate::workspace::Workspace::open(restarted_store.clone(), dir.clone()).unwrap()
        ));
        let (listener, _) = bind(&dir.join("restarted.sock")).unwrap();
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_server = stop.clone();
        let server = std::thread::spawn(move || {
            Server::new(Arc::try_unwrap(restarted).ok().expect("only the server owns services"))
                .serve(listener, None, Some(unsafe { libc::geteuid() }), stop_server);
        });
        let mut retry_socket = UnixStream::connect(dir.join("restarted.sock")).unwrap();
        retry_socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut retry_reader = BufReader::new(retry_socket.try_clone().unwrap());
        writeln!(retry_socket, "{}", json!({"jsonrpc":"2.0","id":3,"method":"system.hello","params":{"protocol":"1.0","actor":"human:socket-fixture"}})).unwrap();
        line.clear(); retry_reader.read_line(&mut line).unwrap();
        writeln!(retry_socket, "{}", json!({"jsonrpc":"2.0","id":5,"method":"system.status","params":{}})).unwrap();
        line.clear(); retry_reader.read_line(&mut line).unwrap();
        let status_after_restart: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(status_after_restart["result"]["geo"]["home"]["label"], "socket crash home");
        writeln!(retry_socket, "{}", json!({"jsonrpc":"2.0","id":4,"method":"actions.confirm","params":{"plan":plan_id}})).unwrap();
        line.clear(); retry_reader.read_line(&mut line).unwrap();
        let denied: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(denied["error"]["data"]["code"], "OUTCOME_UNKNOWN");
        assert_eq!(denied["error"]["data"]["retry"], "inspect_state");
        let after_retry = restarted_store.lock().unwrap().module("desktop").get("state").unwrap().unwrap();
        assert_eq!(after_retry["geo_home"], saved["geo_home"]);
        drop(retry_reader); drop(retry_socket);
        stop.store(true, Ordering::Relaxed);
        server.join().unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    const CRASH_DB_ENV: &str = "SYMBIOT_EXECUTOR_CRASH_DB";
    const CRASH_KEY_ENV: &str = "SYMBIOT_EXECUTOR_CRASH_KEY";

    #[test]
    fn action_executor_crash_child_exits_after_apply_before_journal_result() {
        let (Some(db), Some(key)) = (
            std::env::var_os(CRASH_DB_ENV),
            std::env::var_os(CRASH_KEY_ENV),
        ) else {
            return;
        };
        let store = crate::store::EventStore::open(std::path::Path::new(&db), key.to_str().unwrap()).unwrap();
        let store_handle = Arc::new(Mutex::new(store));
        let services = crash_fixture_services(store_handle.clone());
        let plan_id = {
            let mut write = services.write.lock().unwrap();
            let mut destinations = crate::destinations::Table::default();
            let plan = crate::writeapi::create(
                &mut write,
                "human:crash-fixture",
                &json!({"steps":[{"tool":"profiles.set_active","args":{"name":"read-only"}}]}),
                "2026-10-20T10:00:00Z",
                &mut destinations,
            )
            .unwrap();
            plan["plan"]["id"].as_str().unwrap().to_owned()
        };
        let params = json!({"plan":plan_id});
        let _ = write_call_observed(
            &services,
            Some("human:crash-fixture"),
            "actions.confirm",
            &params,
            json!(1),
            |result, _pipeline, state| {
                assert!(result.is_ok(), "the real write executor must apply the confirmed action: {result:?}");
                assert_eq!(state.profiles.active_name(), "read-only");
                store_handle
                    .lock()
                    .unwrap()
                    .module("crash.fixture.effect")
                    .put("applied", &json!({"count":1,"plan_id":plan_id}))
                    .unwrap();
                std::process::exit(73);
            },
        );
        panic!("crash hook should have exited the child process");
    }

    #[test]
    fn action_executor_process_crash_keeps_applied_effect_unknown_and_refuses_retry() {
        let dir = std::env::temp_dir().join(format!(
            "symbiot-action-executor-crash-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("agent.db");
        let key = "f".repeat(64);
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "toolapi::reliability_error_tests::action_executor_crash_child_exits_after_apply_before_journal_result",
                "--exact",
                "--nocapture",
            ])
            .env(CRASH_DB_ENV, &db)
            .env(CRASH_KEY_ENV, &key)
            .output()
            .unwrap();
        assert_eq!(child.status.code(), Some(73), "child must die at the injected executor boundary; stdout={} stderr={}", String::from_utf8_lossy(&child.stdout), String::from_utf8_lossy(&child.stderr));

        let store = crate::store::EventStore::open(&db, &key).unwrap();
        let effect = store.module("crash.fixture.effect").get("applied").unwrap().unwrap();
        assert_eq!(effect["count"], 1);
        let plan_id = effect["plan_id"].as_str().unwrap().to_owned();
        let journal = store.module("action.reconciliation");
        let records = crate::action_reconciliation::list(&journal).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0]["plan_id"], plan_id);
        assert_eq!(records[0]["state"], "unknown");

        let store_handle = Arc::new(Mutex::new(store));
        let restarted = crash_fixture_services(store_handle.clone());
        let retry = write_call(
            &restarted,
            Some("human:crash-fixture"),
            "actions.confirm",
            &json!({"plan":plan_id}),
            json!(2),
        );
        assert_eq!(retry["error"]["data"]["code"], "OUTCOME_UNKNOWN");
        assert_eq!(retry["error"]["data"]["outcome"], "unknown");
        assert_eq!(retry["error"]["data"]["retryable"], false);
        assert_eq!(retry["error"]["data"]["retry"], "inspect_state");
        assert_eq!(store_handle.lock().unwrap().module("crash.fixture.effect").get("applied").unwrap().unwrap()["count"], 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failed_outcome_persistence_never_reports_action_success() {
        let reply = outcome_record_failure(json!(17), "database is read-only");
        assert_eq!(reply["id"], 17);
        assert_eq!(reply["error"]["data"]["code"], "OUTCOME_UNKNOWN");
        assert_eq!(reply["error"]["data"]["outcome"], "unknown");
        assert_eq!(reply["error"]["data"]["retryable"], false);
        assert_eq!(reply["error"]["data"]["retry"], "inspect_state");
        assert!(reply["error"]["message"].as_str().unwrap().contains("could not be recorded"));
        assert!(reply.get("result").is_none());
    }

    #[test]
    fn rate_limit_is_bounded_retry_but_timeout_is_unknown_and_never_replayed() {
        let limited = err(json!(1), -32000, "slow down", "RATE_LIMITED");
        assert_eq!(limited["error"]["data"]["code"], "RATE_LIMITED");
        assert_eq!(limited["error"]["data"]["outcome"], "not_admitted");
        assert_eq!(limited["error"]["data"]["retryable"], true);
        assert_eq!(limited["error"]["data"]["retry"], "after_backoff");

        let timeout = err(json!(2), -32000, "no reply", "TIMEOUT");
        assert_eq!(timeout["error"]["data"]["outcome"], "unknown");
        assert_eq!(timeout["error"]["data"]["retryable"], false);
        assert_eq!(timeout["error"]["data"]["retry"], "inspect_state");

        let denied = err(json!(3), -32000, "denied", "DENIED_BY_ACTOR");
        assert_eq!(denied["error"]["data"]["outcome"], "not_admitted");
        assert_eq!(denied["error"]["data"]["code"], "DENIED_BY_ACTOR");
    }
}
