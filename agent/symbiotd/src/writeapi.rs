//! The write path over the socket — `plan.create`, `plan.confirm`,
//! `plan.execute`, and the tools they run.
//!
//! `toolapi.rs` answered every write with "the plan lifecycle is not in
//! increment 0". Three buttons in the App called straight through it:
//! "Not a problem" and "Block it" on a destination, and revoking a paired
//! client. All three were dead controls — the gate `check_tools.py` reports as
//! "dangling (App, prod)".
//!
//! `plan.rs`, `profiles.rs`, `audit.rs` and `response.rs` were all built and
//! tested in isolation. This is the glue, and it is deliberately thin: every
//! rule it needs already has a home.
//!
//! The hard lines it enforces, none of which is re-decided here:
//!
//!   * **P3, AI proposes and a human decides.** A write NEVER happens inside
//!     the call that asks for it. `plan.create` returns a plan with a gate per
//!     step; a step gated `confirm` runs only after `plan.confirm`, and only
//!     `plan.confirm` from a `human` actor counts (`Plan::confirm` enforces
//!     that, not this file).
//!   * **P2, confirm before destructive.** `gate_for` takes the strictest of
//!     the profile, the effect and the actor, so no profile can make a
//!     destructive step automatic.
//!   * **P6, redact before write.** The audit record goes through the same
//!     redactor as everything else before it is hashed, or the hash chain
//!     would certify unredacted text.
//!
//! What it does NOT do: apply a change that needs privilege it does not have.
//! `response::block_ip` computes an `nft` change set; running it needs root.
//! When the daemon cannot, the result says `applied: false` with the reason
//! rather than reporting a block that did not happen — a security tool that
//! claims an action it did not take is worse than one that admits it cannot.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::Duration;

use crate::audit::AuditLog;
use crate::destinations::Table;
use crate::plan::{self, Effect, Plan, PlanError, StepRequest, ToolFacts, ToolOutcome};
use crate::profiles::{Gate, ProfileSet};
use crate::response::{self, Environment};

/// Every write tool this Agent serves, with the facts the planner needs.
///
/// `plan.rs` asks for these through a closure so it can be tested without a
/// registry. This is the real table, and it is the ONLY place a write tool's
/// effect is declared: a tool missing from here is unknown to the planner and
/// `Plan::build` rejects the whole plan naming the step, which is the right
/// failure — better than a step that runs with a guessed effect.
pub fn write_facts(name: &str) -> Option<ToolFacts> {
    // The fourth column is `supports_dry_run`, and it must be true for
    // exactly the tools `perform` has a dry-run branch for. It used to
    // delegate to `response::supports_dry_run`, which only knows the response
    // tools — so a dry run of a verdict change came back
    // `not_previewable` for a tool that previews perfectly well, and the
    // preview a user asked for silently did nothing.
    let (category, effect, reversible, previewable) = match name {
        // A verdict is a note on a cached destination. It changes no system
        // state, and setting it back is the undo, so it is a plain write.
        // `policy_change`: a verdict is Symbiot's own policy about a place,
        // not a change to the machine. The category comes from
        // `action-schema.md` §3's FIXED set — inventing one ("triage", which
        // is what I reached for first) makes the registry disable the tool
        // with a reason, which is how this was caught.
        "destinations.set_verdict" => ("policy_change", Effect::Write, true, true),
        // Blocking is destructive: it cuts traffic the user may depend on.
        // P2 gives it `confirm` under every profile.
        "response.block_ip" => ("network_block", Effect::Destructive, true, true),
        "response.unblock_ip" => ("network_unblock", Effect::Write, true, true),
        // Revoking takes a device's access away. Destructive, and the device
        // cannot undo it from its own side — which is the point.
        // Not previewable: the tool is refused outright in this build, so
        // there is nothing to show a preview OF.
        "pairing.revoke_client" => ("device_change", Effect::Destructive, false, false),
        _ => return None,
    };
    Some(ToolFacts {
        name: name.to_string(),
        category: category.to_string(),
        effect,
        reversible,
        timeout: Duration::from_secs(5),
        supports_dry_run: previewable,
        // Args are validated against the registry's schema in `toolapi`
        // before anything reaches here, so this is the planner's own
        // permissive copy rather than a second, drifting source of truth.
        input_schema: json!({"type": "object"}),
    })
}

/// A plan the Agent is holding, plus who asked for it.
pub struct Held {
    pub plan: Plan,
    /// Results per step id, so `plan.get` can answer what a step returned
    /// without re-running anything.
    pub results: HashMap<String, Value>,
}

/// Everything the write path owns. One mutex in `Services` rather than four.
pub struct WriteState {
    pub profiles: ProfileSet,
    pub plans: HashMap<String, Held>,
    pub audit: AuditLog,
    /// Monotonic, so plan ids are stable and sortable within a run. Not a
    /// random id: a human reading the audit log should be able to say which
    /// plan came first.
    next_id: u64,
    /// What `block_guard` must never block. Empty by default, which is the
    /// SAFE direction only for the guards it cannot check — see
    /// `set_environment`.
    pub env: Environment,
    /// Whether this process can actually apply a privileged change. Set at
    /// startup from the real uid; a test sets it either way.
    pub privileged: bool,
}

impl Default for WriteState {
    fn default() -> Self {
        WriteState {
            profiles: ProfileSet::default(),
            plans: HashMap::new(),
            audit: AuditLog::from_records(Vec::new(), None),
            next_id: 1,
            env: Environment::default(),
            privileged: false,
        }
    }
}

/// How many plans the Agent keeps. A plan is small, but a client that creates
/// one per click and never executes it would grow the map forever.
const MAX_PLANS: usize = 64;

impl WriteState {
    fn new_id(&mut self) -> String {
        let id = format!("plan-{:04}", self.next_id);
        self.next_id += 1;
        id
    }

    /// Drop the oldest terminal plans once the map is full.
    ///
    /// Terminal only: an unfinished plan is one a human may still be looking
    /// at in a confirmation dialog, and evicting it would make the Confirm
    /// button fail with "no such plan" for no reason the user can see.
    fn evict(&mut self) {
        if self.plans.len() <= MAX_PLANS {
            return;
        }
        let mut done: Vec<String> = self
            .plans
            .iter()
            .filter(|(_, h)| h.plan.state.is_terminal())
            .map(|(k, _)| k.clone())
            .collect();
        done.sort();
        for k in done.iter().take(self.plans.len() - MAX_PLANS) {
            self.plans.remove(k);
        }
    }
}

/// The error shape `toolapi` turns into a JSON-RPC error.
#[derive(Debug)]
pub struct WriteError {
    pub message: String,
    pub code: &'static str,
}

fn invalid(message: impl Into<String>) -> WriteError {
    WriteError { message: message.into(), code: "INVALID_ARGS" }
}

impl From<PlanError> for WriteError {
    fn from(e: PlanError) -> Self {
        WriteError { message: e.to_string(), code: e.code() }
    }
}

/// `plan.create`: validate and gate, run NOTHING.
///
/// The returned plan carries each step's gate, so the App can show the
/// confirmation for exactly the steps that need one instead of asking about
/// all of them or none.
pub fn create(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
) -> Result<Value, WriteError> {
    let steps = params["steps"]
        .as_array()
        .ok_or_else(|| invalid("steps must be an array"))?;
    if steps.is_empty() {
        return Err(invalid("a plan with no steps is not a plan"));
    }
    let mut requests = Vec::new();
    for (i, s) in steps.iter().enumerate() {
        let tool = s["tool"]
            .as_str()
            .ok_or_else(|| invalid(format!("step {i} has no tool")))?;
        requests.push(StepRequest {
            // A caller may name its steps; otherwise they are numbered, so
            // every step has an id to confirm by.
            id: s["id"].as_str().unwrap_or(&format!("s{}", i + 1)).to_string(),
            tool: tool.to_string(),
            args: s.get("args").cloned().unwrap_or(json!({})),
            declared_effect: s["effect"].as_str().and_then(Effect::parse),
        });
    }

    let id = st.new_id();
    let dry_run = params["dry_run"].as_bool().unwrap_or(false);
    let plan = Plan::build(&id, actor, &requests, &write_facts, st.profiles.active(), dry_run)?;
    let out = plan.to_json();
    st.audit.append(
        "plan.created",
        &id,
        actor,
        now,
        json!({"steps": plan.steps.len(), "dry_run": dry_run,
               "profile": st.profiles.active_name()}),
    );
    st.plans.insert(id, Held { plan, results: HashMap::new() });
    st.evict();
    Ok(out)
}

fn held<'a>(st: &'a mut WriteState, params: &Value) -> Result<&'a mut Held, WriteError> {
    let id = params["plan"].as_str().unwrap_or("");
    st.plans
        .get_mut(id)
        .ok_or(WriteError { message: format!("no plan {id}"), code: "NOT_FOUND" })
}

/// `plan.confirm`: a human agrees to a step.
///
/// `Plan::confirm` is what refuses a non-human actor, and `--all-non-destructive`
/// is what refuses to sweep a destructive step up with the rest. Neither rule
/// is restated here, so neither can drift.
pub fn confirm(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
) -> Result<Value, WriteError> {
    // Read before the mutable borrow of the plan, because the audit append
    // below needs the state too.
    let profile = st.profiles.active_name().to_string();
    let h = held(st, params)?;
    let all = params["all_non_destructive"].as_bool().unwrap_or(false);
    let step = params["step"].as_str();
    let confirmed = h.plan.confirm(actor, step, all)?;
    let out = h.plan.to_json();
    let plan_id = h.plan.id.clone();
    st.audit.append(
        "plan.confirmed",
        &plan_id,
        actor,
        now,
        json!({"steps": confirmed, "profile": profile}),
    );
    Ok(out)
}

/// `plan.execute`: advance the plan as far as its gates allow.
///
/// Stops at the first step still awaiting a confirmation rather than skipping
/// it, so "execute" on a plan with an unconfirmed destructive step does the
/// safe steps and then waits — which is `advance`'s own behaviour, not a
/// decision made here.
pub fn execute(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
    dests: &mut Table,
) -> Result<Value, WriteError> {
    let privileged = st.privileged;
    let env = st.env.clone();
    let h = held(st, params)?;
    let dry_run = h.plan.dry_run;

    // Collected during the run and appended to the audit afterwards: the
    // invoker holds a mutable borrow of the destinations table, and the audit
    // lives on `st`, so one of the two has to wait.
    let mut done: Vec<Value> = Vec::new();
    let mut results: Vec<(String, Value)> = Vec::new();

    let mut invoke = |step: &crate::plan::Step, dry: bool| -> ToolOutcome {
        let started = std::time::Instant::now();
        let r = perform(&step.tool, &step.args, actor, now, dry || dry_run, dests, &env, privileged);
        let took = started.elapsed();
        match r {
            Ok(v) => {
                done.push(json!({"step": step.id, "tool": step.tool, "ok": true,
                                 "applied": v["applied"].as_bool().unwrap_or(true)}));
                results.push((step.id.clone(), v.clone()));
                ToolOutcome {
                    ok: true,
                    undo: v.get("undo").cloned(),
                    result: v,
                    error: None,
                    took,
                }
            }
            Err(e) => {
                done.push(json!({"step": step.id, "tool": step.tool, "ok": false,
                                 "error": e.code}));
                ToolOutcome {
                    ok: false,
                    result: json!({}),
                    undo: None,
                    error: Some((e.code.to_string(), e.message)),
                    took,
                }
            }
        }
    };

    let changes = plan::advance(&mut h.plan, &mut plan::Run { invoke: &mut invoke });
    let out = h.plan.to_json();
    let plan_id = h.plan.id.clone();
    for (sid, v) in results {
        h.results.insert(sid, v);
    }
    let step_states: Vec<Value> = changes
        .into_iter()
        .map(|(id, s)| json!({"step": id, "state": s.as_str()}))
        .collect();

    for d in &done {
        st.audit.append(
            if d["ok"].as_bool() == Some(true) { "step.ran" } else { "step.failed" },
            &plan_id,
            actor,
            now,
            d.clone(),
        );
    }
    Ok(json!({"plan": out, "changes": step_states, "ran": done}))
}

/// `plan.get`: the plan as it stands, plus what each finished step returned.
pub fn get(st: &mut WriteState, params: &Value) -> Result<Value, WriteError> {
    let h = held(st, params)?;
    let results: Value = h
        .results
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect::<serde_json::Map<_, _>>()
        .into();
    Ok(json!({"plan": h.plan.to_json(), "results": results}))
}

/// Actually do the thing.
///
/// This is the only function in the write path that changes anything, which is
/// why the gate decision is nowhere near it: by the time a call arrives here
/// the plan has already decided it may run.
#[allow(clippy::too_many_arguments)]
fn perform(
    tool: &str,
    args: &Value,
    actor: &str,
    now: &str,
    dry_run: bool,
    dests: &mut Table,
    env: &Environment,
    privileged: bool,
) -> Result<Value, WriteError> {
    match tool {
        "destinations.set_verdict" => {
            let ip = args["ip"].as_str().ok_or_else(|| invalid("ip is required"))?;
            let v = args["verdict"]
                .as_str()
                .and_then(crate::destinations::Verdict::parse)
                .ok_or_else(|| invalid("verdict must be ok|watch|flagged"))?;
            // Through `key_for`, so a LAN address lands on the aggregate the
            // cache actually holds rather than failing as "not found".
            let key = Table::key_for(ip);
            if dry_run {
                return Ok(json!({"would": format!("mark {key} {}", v.as_str()),
                                 "applied": false, "dry_run": true}));
            }
            let before = dests.verdict(&key);
            let rec = dests.set_verdict(&key, v, actor, now).ok_or(WriteError {
                message: format!("no destination {ip}"),
                code: "NOT_FOUND",
            })?;
            Ok(json!({
                "destination": rec,
                "applied": true,
                // The undo is the previous verdict, so "Not a problem" can be
                // taken back to exactly what it was and not to a default.
                "undo": before.map(|b| json!({
                    "tool": "destinations.set_verdict",
                    "args": {"ip": ip, "verdict": b.as_str()}
                })),
            }))
        }
        "response.block_ip" => {
            let ip = args["ip"].as_str().ok_or_else(|| invalid("ip is required"))?;
            let direction = args["direction"].as_str().unwrap_or("both");
            let secs = args["duration_secs"].as_u64();
            let outcome = response::block_ip(ip, direction, secs, env, dry_run)
                .map_err(|r| WriteError { message: r.to_string(), code: r.code() })?;
            let mut v = outcome.to_json();
            // The honest part. `block_ip` computes an `nft` change set; it
            // does not run it, and running it needs root. Reporting a block
            // that did not happen is the one answer a user cannot check, so
            // the result says which it was and why.
            v["applied"] = json!(false);
            v["not_applied_because"] = json!(if dry_run {
                "dry run: nothing was changed"
            } else if !privileged {
                "symbiotd is not running with the privilege to change the firewall, \
                 so the rule was computed and recorded but not applied"
            } else {
                "applying firewall rules needs the privileged helper, which this \
                 build does not ship"
            });
            Ok(v)
        }
        "response.unblock_ip" => {
            let ip = args["ip"].as_str().ok_or_else(|| invalid("ip is required"))?;
            let direction = args["direction"].as_str().unwrap_or("both");
            let outcome = response::unblock_ip(ip, direction, dry_run)
                .map_err(|r| WriteError { message: r.to_string(), code: r.code() })?;
            let mut v = outcome.to_json();
            v["applied"] = json!(false);
            v["not_applied_because"] = json!("the firewall is changed by the \
                privileged helper, which this build does not ship");
            Ok(v)
        }
        // Revoking is real and needs no privilege — the client list is the
        // Agent's own — but the pairing store is not loaded in this process
        // yet, so the tool refuses instead of pretending.
        "pairing.revoke_client" => Err(WriteError {
            message: "pairing is not served over the socket yet: revoke from the \
                      machine itself with `symbiotd pair --revoke`"
                .into(),
            code: "UNAVAILABLE",
        }),
        other => Err(WriteError {
            message: format!("{other} is not a write tool this Agent performs"),
            code: "NOT_FOUND",
        }),
    }
}

/// The gate a step WOULD get, for a client that wants to know before asking.
/// Used by `plan.preview` in the CLI and by tests; the planner computes its
/// own.
pub fn gate_of(st: &WriteState, tool: &str, actor: &str) -> Option<Gate> {
    let f = write_facts(tool)?;
    Some(plan::gate_for(st.profiles.active(), &f.category, f.effect, actor))
}
