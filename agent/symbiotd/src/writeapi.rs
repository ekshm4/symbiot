//! The write path over the socket — `actions.plan`, `actions.confirm`,
//! `actions.get` and friends, and the tools they run.
//!
//! The method names are `tool-api.md` §1's, and that list has no
//! `actions.execute`: submitting a plan runs the steps whose gate is already
//! `auto`, and CONFIRMING a step is what runs that one. There is no separate
//! "now do it" call, which is the right shape — a confirm that did not run
//! the step would leave the user wondering whether anything happened, and an
//! execute that ran unconfirmed steps would be P3 with extra steps.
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
use crate::health::Health;
use crate::pairing::Pairing;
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
        // Not reversible and not previewable. Revoking is immediate and the
        // device cannot undo it from its own side — which is the point — and
        // a preview of "this device loses access" tells the user nothing the
        // description has not already said.
        "pairing.revoke_client" => ("device_change", Effect::Destructive, false, false),
        // Pausing blinds the tool, so it is `capture_change` — which
        // `routine-maintenance` DENIES. That is deliberate: the default
        // profile does not let anything stop the watching, and a user who
        // means it switches profile. Resuming is the same category, because
        // a one-way gate would let a rule pause capture and nothing put it
        // back.
        "capture.pause" => ("capture_change", Effect::Write, true, true),
        "capture.resume" => ("capture_change", Effect::Write, true, true),
        "privacy.set_enabled" | "rules.set_enabled" => ("policy_change", Effect::Write, true, true),
        "traffic.start" | "traffic.stop" => ("config_change", Effect::Write, false, true),
        "ml.set_label" => ("model_change", Effect::Write, false, true),
        "docker.reconcile" | "docker.stop_watching" => {
            ("config_change", Effect::Write, false, false)
        }
        "file.baseline.reconcile" | "file.baseline.stop_watching" => {
            ("config_change", Effect::Write, false, false)
        }
        "assessment.jobs.start" | "vulnerability.evaluations.start" | "config_check.runs.start" => ("config_change", Effect::Write, false, false),
        "content.import" | "lookups.update" => ("config_change", Effect::Write, false, false),
        "ml.train" | "ml.cancel_training" | "ml.activate_model" => {
            ("model_change", Effect::Write, false, true)
        }
        "geo.configure" | "geo.set_home" | "geo.clear_home" => {
            ("config_change", Effect::Write, false, true)
        }
        "profiles.set_active" => ("config_change", Effect::Destructive, false, true),
        "terminal.run" => ("shell_exec", Effect::Destructive, false, true),
        "checkpoints.create" | "canvas.save" => ("config_change", Effect::Write, false, true),
        "checkpoints.restore" => ("file_write", Effect::Destructive, false, true),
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
        describe,
    })
}

/// `action-schema.md` §2's `step.description`: what this call will do, in a
/// sentence, for these arguments.
///
/// This is the line a person reads in the confirm dialog, so it names the
/// subject ("9.9.9.9") rather than describing the category of thing being
/// done. "A network change was requested" is the kind of sentence that gets
/// clicked through.
///
/// It says what WILL happen, never that something has happened: the dialog is
/// shown before anyone has agreed.
fn describe(tool: &str, args: &Value) -> String {
    let ip = args["ip"].as_str().unwrap_or("that address");
    match tool {
        "profiles.set_active" => format!(
            "switch the execution profile to {} for this Agent session",
            args["name"].as_str().unwrap_or("unknown")
        ),
        "terminal.run" => format!(
            "run this command as the Agent user in its workspace: {}",
            crate::workspace::clean(&args["command"])
        ),
        "destinations.set_verdict" => {
            let what = match args["verdict"].as_str() {
                Some("ok") => "fine",
                Some("watch") => "worth watching",
                Some("flagged") => "a problem",
                // The schema's enum catches anything else first; if it ever
                // gets here, quote it rather than inventing a word for it.
                other => return format!("mark {ip} as {}", other.unwrap_or("?")),
            };
            format!(
                "mark {ip} as {what} — this changes what Symbiot shows, \
                     not what the machine does"
            )
        }
        "response.block_ip" => {
            let dir = match args["direction"].as_str().unwrap_or("both") {
                "in" => "incoming traffic from",
                "out" => "outgoing traffic to",
                _ => "all traffic to and from",
            };
            match args["duration_secs"].as_u64() {
                Some(s) => format!("stop {dir} {ip} for {s} seconds"),
                None => format!("stop {dir} {ip} until it is unblocked"),
            }
        }
        "response.unblock_ip" => format!("let this machine talk to {ip} again"),
        "pairing.revoke_client" => format!(
            "take away the access of the paired device {}",
            args["client_id"].as_str().unwrap_or("named in this step"),
        ),
        // Says what stops, not just "pause capture": a user agreeing to this
        // is agreeing to stop seeing what the machine does.
        "capture.pause" => "stop recording what this machine does — nothing is \
                            watched until capture is resumed"
            .to_string(),
        "capture.resume" => "start recording what this machine does again".to_string(),
        other => crate::plan::describe_generic(other, args),
    }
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
    /// The paired remote clients.
    ///
    /// IN MEMORY, and that is a real limitation rather than a shortcut: this
    /// build has no TLS, so no client can pair in the first place, and the
    /// list is empty on every machine it runs on. When pairing starts working
    /// it needs a store that survives a restart, or every paired device is
    /// silently unpaired by `systemctl restart`. The tool descriptions say
    /// so; `pairing.list_clients` answering `[]` is the truth here, and the
    /// revoke path is wired now so it is not written for the first time on
    /// the day someone needs to cut a device off.
    pub pairing: Pairing,
    /// The live capture state, so `capture.pause` can actually pause.
    ///
    /// `Option` because a unit test has no daemon: `None` means this process
    /// has no capture to pause, and the tool says that rather than reporting
    /// a pause nobody performed.
    pub capture: Option<std::sync::Arc<Health>>,
    /// The alerts this Agent has raised.
    ///
    /// Here rather than in `PipelineState` because `alerts.set_status` is a
    /// write and the audit record for it belongs in the same lock: an alert
    /// marked a false positive with no audit entry is a triage decision
    /// nobody can trace.
    pub alerts: crate::alert::Alerts,
    /// Where the alerts are persisted, when this process has a store.
    ///
    /// `None` in a unit test. A triage decision that is only in memory is one
    /// a restart silently undoes, so `alerts.set_status` writes through —
    /// and when there is nowhere to write, the caller is told rather than
    /// being given a success that will not survive.
    pub alert_store: Option<std::sync::Arc<std::sync::Mutex<crate::store::EventStore>>>,
    /// The rules this Agent loaded.
    ///
    /// Here rather than beside the pipeline because BOTH sides need it: the
    /// detect pass matches against it on every batch, and `rules.list` reads
    /// it over the socket. Two copies would be two answers to "which rules
    /// are running".
    pub rules: crate::rules::RuleSet,
    pub lookup_catalog: crate::lookup_catalog::Catalog,
    pub lookups: crate::enrich::LookupService,
    pub lookup_error: Option<String>,
    pub workspace: crate::workspace::Shared,
    pub base_rules: Option<Vec<crate::rules::Rule>>,
    pub effective_config: Value,
    pub content_trust_keys: std::collections::BTreeMap<String, String>,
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
            pairing: Pairing::default(),
            capture: None,
            alerts: crate::alert::Alerts::default(),
            alert_store: None,
            rules: crate::rules::RuleSet::new(Vec::new(), Vec::new()),
            lookup_catalog: crate::lookup_catalog::Catalog::default(),
            lookups: crate::enrich::LookupService::default(),
            lookup_error: None,
            base_rules: None,
            effective_config: json!({}),
            content_trust_keys: std::collections::BTreeMap::new(),
            workspace: std::sync::Arc::new(std::sync::Mutex::new(
                crate::workspace::Workspace::default(),
            )),
        }
    }
}

/// How many plans the Agent keeps. A plan is small, but a client that creates
/// one per click and never executes it would grow the map forever.
const MAX_PLANS: usize = 64;

impl WriteState {
    fn new_id(&mut self) -> String {
        let epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let id = format!("plan-{}-{epoch}-{:04}", std::process::id(), self.next_id);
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
    /// The step the failure is about, when there is one.
    ///
    /// `action-schema.md` §6.1: a denied step rejects the plan "with the
    /// denied step named", because the requester has to route around it. An
    /// error that says only "denied" leaves them guessing which of twenty
    /// steps to change, so the id travels in the error's `data`.
    pub step: Option<String>,
}

fn invalid(message: impl Into<String>) -> WriteError {
    WriteError {
        message: message.into(),
        code: "INVALID_ARGS",
        step: None,
    }
}

impl From<PlanError> for WriteError {
    fn from(e: PlanError) -> Self {
        WriteError {
            message: e.to_string(),
            code: e.code(),
            step: e.step().map(str::to_string),
        }
    }
}

/// Explicit local-human input runs on the Run gesture. AI uses plan/confirm.
pub fn run_manual_command(
    st: &mut WriteState,
    actor: &str,
    args: &Value,
    now: &str,
) -> Result<Value, WriteError> {
    if crate::toolapi::actor_kind(actor) != "human" {
        return Err(WriteError{message:"Only the local desktop user can run a command directly. AI commands require a plan and approval.".into(),code:"DENIED_BY_ACTOR",step:None});
    }
    if st.profiles.active().gate_for("shell_exec") == Gate::Denied {
        return Err(WriteError {
            message: "The active execution profile does not permit shell commands.".into(),
            code: "DENIED_BY_PROFILE",
            step: None,
        });
    }
    st.audit.append(
        "terminal.requested",
        "",
        actor,
        now,
        crate::workspace::clean(&json!({"command":args["command"],"source":"human_input"})),
    );
    match crate::workspace::execute(&st.workspace, "terminal.run", args, actor, false) {
        Ok(result) => {
            st.audit.append(
                "terminal.started",
                result["command_id"].as_str().unwrap_or(""),
                actor,
                now,
                result.clone(),
            );
            Ok(result)
        }
        Err(message) => {
            st.audit.append(
                "terminal.failed",
                "",
                actor,
                now,
                crate::workspace::clean(&json!({"reason":message})),
            );
            Err(WriteError {
                message,
                code: "INTERNAL",
                step: None,
            })
        }
    }
}

/// Create, validate and gate an action plan.
///
/// A step gated `auto` runs here — "auto" means the profile, the effect and
/// the actor all permit it without asking, so stopping to ask anyway would
/// train the user to click through the asks that matter. A step gated
/// `confirm` runs nothing and waits, which under the default profile
/// (`routine-maintenance`) is every write.
///
/// The returned plan carries each step's gate, so the App can ask about
/// exactly the steps that need it instead of all of them or none.
pub fn create(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
    dests: &mut Table,
) -> Result<Value, WriteError> {
    create_with_before_run(st, actor, params, now, dests, |_| Ok(()))
}

/// Persist an intent before the automatic part of a newly created plan runs.
pub fn create_with_before_run<F>(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
    dests: &mut Table,
    before_run: F,
) -> Result<Value, WriteError>
where
    F: FnOnce(&str) -> Result<(), WriteError>,
{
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
            id: s["id"]
                .as_str()
                .unwrap_or(&format!("s{}", i + 1))
                .to_string(),
            tool: tool.to_string(),
            args: s.get("args").cloned().unwrap_or(json!({})),
            declared_effect: s["effect"].as_str().and_then(Effect::parse),
        });
    }

    let id = st.new_id();
    let dry_run = params["dry_run"].as_bool().unwrap_or(false);
    let mut plan = Plan::build(
        &id,
        actor,
        &requests,
        &write_facts,
        st.profiles.active(),
        dry_run,
    )?;

    // §1's header fields. `goal` is the caller's own words — the request the
    // plan came from — and it is NOT invented when absent: an empty goal
    // renders as no quoted line, while a goal the Agent made up would be put
    // in quotes and attributed to the user.
    plan.created = now.to_string();
    if let Some(t) = params["title"].as_str() {
        plan.title = t.to_string();
    }
    if let Some(g) = params["goal"].as_str() {
        plan.goal = g.to_string();
    }
    if let Some(src) = params["source"].as_str() {
        // The enum is §1's. An unknown source is refused rather than stored,
        // because `source` is what the App uses to decide whether a plan was
        // a person's own idea.
        const SOURCES: [&str; 7] = [
            "user_request",
            "alert",
            "rule",
            "copilot_draft",
            "operator",
            "canvas",
            "remote",
        ];
        if !SOURCES.contains(&src) {
            return Err(invalid(format!(
                "source \"{src}\" is not one of {SOURCES:?}"
            )));
        }
        plan.source = src.to_string();
    }
    if let Some(a) = params["alert_id"].as_str() {
        plan.alert_id = Some(a.to_string());
    }
    let auto_execution = !dry_run && plan.steps.first().is_some_and(|step| step.gate == Gate::Auto);
    st.audit.append(
        "plan.created",
        &id,
        actor,
        now,
        json!({"steps": plan.steps.len(), "dry_run": dry_run,
               "profile": st.profiles.active_name()}),
    );
    st.plans.insert(
        id.clone(),
        Held {
            plan,
            results: HashMap::new(),
        },
    );
    st.evict();
    // Preview-only and confirmation-only plans have no effect to reconcile.
    // An auto-gated step requires a durable intent before `run` reaches it.
    if auto_execution { before_run(&id)?; }
    // Then run what needs no permission. `advance` is what stops at the first
    // gate, so this cannot run a step that was waiting for a human.
    run(st, actor, &id, now, dests)
}

fn held<'a>(st: &'a mut WriteState, params: &Value) -> Result<&'a mut Held, WriteError> {
    let id = params["plan"].as_str().unwrap_or("");
    st.plans.get_mut(id).ok_or(WriteError {
        message: format!("no plan {id}"),
        code: "NOT_FOUND",
        step: None,
    })
}

/// `actions.confirm`: a human agrees to a step, and the step then runs.
///
/// `Plan::confirm` is what refuses a non-human actor, and `--all-non-destructive`
/// is what refuses to sweep a destructive step up with the rest. Neither rule
/// is restated here, so neither can drift.
pub fn confirm(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
    dests: &mut Table,
) -> Result<Value, WriteError> {
    // Read before the mutable borrow of the plan, because the audit append
    // below needs the state too.
    let active = st.profiles.active().clone();
    let profile = active.name.clone();
    let h = held(st, params)?;
    h.plan.reevaluate(&active);
    let all = params["all_non_destructive"].as_bool().unwrap_or(false);
    let step = params["step"].as_str();
    let denied = h
        .plan
        .steps
        .iter()
        .filter(|s| {
            matches!(
                s.state,
                crate::plan::StepState::Pending | crate::plan::StepState::AwaitingConfirm
            )
        })
        .find(|s| s.gate == Gate::Denied && (all || step.map_or(true, |id| s.id == id)));
    if let Some(s) = denied {
        return Err(WriteError {
            message: format!("The active profile denies {}", s.tool),
            code: "DENIED_BY_PROFILE",
            step: Some(s.id.clone()),
        });
    }
    let confirmed = h.plan.confirm(actor, step, all)?;
    let plan_id = h.plan.id.clone();
    st.audit.append(
        "plan.confirmed",
        &plan_id,
        actor,
        now,
        json!({"steps": confirmed, "profile": profile}),
    );
    // The confirmation and the run are one act. A confirm that only changed a
    // gate would leave the user unsure whether anything happened.
    run(st, actor, &plan_id, now, dests)
}

/// Advance a plan as far as its gates allow, and record what ran.
///
/// Not a socket method: `tool-api.md` has no `actions.execute`. It is reached
/// from `actions.plan` and `actions.confirm`, which are the two moments a
/// plan may legitimately move.
fn run(
    st: &mut WriteState,
    actor: &str,
    plan_id: &str,
    now: &str,
    dests: &mut Table,
) -> Result<Value, WriteError> {
    let privileged = st.privileged;
    let env = st.env.clone();
    // Out of `st` for the duration, and back in below. `held()` borrows
    // `st.plans` mutably, so the invoker cannot reach another field of `st`
    // while it runs — the same reason the destinations table is passed in.
    let mut pairing = std::mem::take(&mut st.pairing);
    // Cloned rather than taken: `Health` is behind an `Arc` and shared with
    // the capture thread, so taking it would leave the daemon's own state
    // somewhere else for the duration of the run.
    let capture = st.capture.clone();
    let workspace = st.workspace.clone();
    let mut profiles = st.profiles.clone();
    let h = held(st, &json!({"plan": plan_id}))?;
    let dry_run = h.plan.dry_run;

    // Collected during the run and appended to the audit afterwards: the
    // invoker holds a mutable borrow of the destinations table, and the audit
    // lives on `st`, so one of the two has to wait.
    let mut done: Vec<Value> = Vec::new();
    let mut results: Vec<(String, Value)> = Vec::new();

    let mut invoke = |step: &crate::plan::Step, dry: bool| -> ToolOutcome {
        let started = std::time::Instant::now();
        let r = perform(PerformArgs {
            tool: &step.tool,
            args: &step.args,
            actor,
            now,
            dry_run: dry || dry_run,
            dests,
            pairing: &mut pairing,
            capture: capture.as_deref(),
            env: &env,
            privileged,
            workspace: &workspace,
            profiles: &mut profiles,
        });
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

    let changes = plan::advance(
        &mut h.plan,
        &mut plan::Run {
            invoke: &mut invoke,
        },
    );
    // The invoker goes first: it borrows `results`, `done` and `pairing`, and
    // every one of them is read below.
    drop(invoke);
    let out = h.plan.to_json();
    let plan_id = h.plan.id.clone();
    for (sid, v) in results {
        h.results.insert(sid, v);
    }
    st.pairing = pairing;
    apply_rule_overrides(st);
    st.profiles = profiles;
    let step_states: Vec<Value> = changes
        .into_iter()
        .map(|(id, s)| json!({"step": id, "state": s.as_str()}))
        .collect();

    for d in &done {
        st.audit.append(
            if d["ok"].as_bool() == Some(true) {
                "step.ran"
            } else {
                "step.failed"
            },
            &plan_id,
            actor,
            now,
            d.clone(),
        );
    }
    Ok(json!({"plan": out, "changes": step_states, "ran": done}))
}

/// `actions.cancel`: stop a plan. Never traps the user in a plan they started.
pub fn cancel(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
) -> Result<Value, WriteError> {
    let h = held(st, params)?;
    h.plan.cancel();
    let out = h.plan.to_json();
    let plan_id = h.plan.id.clone();
    st.audit
        .append("plan.cancelled", &plan_id, actor, now, json!({}));
    Ok(out)
}

/// `actions.retry_step` / `actions.skip_step`: behaviour 8's continuations.
///
/// Retrying re-runs immediately, because a retry with no run is a button that
/// appears to do nothing. Skipping does not, since the point is to move past
/// the step — the next `actions.confirm` carries the plan on.
pub fn step_control(
    st: &mut WriteState,
    actor: &str,
    method: &str,
    params: &Value,
    now: &str,
    dests: &mut Table,
) -> Result<Value, WriteError> {
    step_control_with_before_run(st, actor, method, params, now, dests, |_, _| Ok(()))
}

/// Persist an intent before an explicit retry can execute a step again.
pub fn step_control_with_before_run<F>(
    st: &mut WriteState,
    actor: &str,
    method: &str,
    params: &Value,
    now: &str,
    dests: &mut Table,
    before_run: F,
) -> Result<Value, WriteError>
where
    F: FnOnce(&str, &str) -> Result<(), WriteError>,
{
    let step = params["step"]
        .as_str()
        .ok_or_else(|| invalid("step is required"))?
        .to_string();
    let h = held(st, params)?;
    let plan_id = h.plan.id.clone();
    match method {
        "actions.retry_step" => {
            h.plan.retry_step(&step)?;
            if !h.plan.dry_run { before_run(&plan_id, &step)?; }
            st.audit
                .append("step.retried", &plan_id, actor, now, json!({"step": step}));
            run(st, actor, &plan_id, now, dests)
        }
        _ => {
            h.plan.skip_step(&step)?;
            let out = h.plan.to_json();
            st.audit
                .append("step.skipped", &plan_id, actor, now, json!({"step": step}));
            Ok(json!({"plan": out, "changes": [], "ran": []}))
        }
    }
}

/// `actions.list`: every plan this Agent is holding, newest id last.
pub fn list(st: &WriteState) -> Value {
    let mut ids: Vec<&String> = st.plans.keys().collect();
    ids.sort();
    json!({"items": ids.iter().map(|i| st.plans[*i].plan.to_json()).collect::<Vec<_>>()})
}

/// `audit.query`: the hash-chained log, and whether it still verifies.
///
/// The chain status travels WITH the records on purpose. A reader shown the
/// log without it cannot tell a sound log from a tampered one, and that is
/// the only thing the chain is for.
pub fn audit_query(st: &WriteState, params: &Value) -> Value {
    let limit = params["limit"].as_u64().unwrap_or(200).min(1000) as usize;
    let items = st.audit.query(
        params["since"].as_str(),
        params["until"].as_str(),
        params["actor"].as_str(),
        params["kind"].as_str(),
        params["subject"].as_str(),
        limit,
    );
    let v = st.audit.verify();
    json!({
        "items": items,
        "chain": {
            "ok": matches!(v, crate::audit::VerifyResult::Ok),
            "broken_at": st.audit.broken_id(v),
            // Which half failed: the record's content, or its back-link.
            // Different incidents, different responses.
            "reason": st.audit.break_kind(v),
            // Records VERIFIED, which is not the same as records held: the
            // App shows a tick only when something was actually checked.
            "checked": st.audit.checked(v),
            "records": st.audit.len(),
        },
    })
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

/// Everything one step needs to run. A struct rather than nine positional
/// arguments, which is how `&mut Table` and `&mut Pairing` end up swapped.
struct PerformArgs<'a> {
    tool: &'a str,
    args: &'a Value,
    actor: &'a str,
    now: &'a str,
    dry_run: bool,
    dests: &'a mut Table,
    pairing: &'a mut Pairing,
    capture: Option<&'a Health>,
    env: &'a Environment,
    privileged: bool,
    workspace: &'a crate::workspace::Shared,
    profiles: &'a mut ProfileSet,
}

/// Actually do the thing.
///
/// This is the only function in the write path that changes anything, which is
/// why the gate decision is nowhere near it: by the time a call arrives here
/// the plan has already decided it may run.
fn perform(p: PerformArgs<'_>) -> Result<Value, WriteError> {
    let PerformArgs {
        tool,
        args,
        actor,
        now,
        dry_run,
        dests,
        pairing,
        capture,
        env,
        privileged,
        workspace,
        profiles,
    } = p;
    match tool {
        "profiles.set_active" => {
            let name = args["name"]
                .as_str()
                .ok_or_else(|| invalid("Profile name required"))?;
            if dry_run {
                return Ok(
                    json!({"applied":false,"dry_run":true,"would":format!("Use profile {name}")}),
                );
            }
            profiles.set_active(name, actor).map_err(|e| WriteError {
                message: e.to_string(),
                code: e.code(),
                step: None,
            })?;
            Ok(json!({"applied":true,"active_profile":profiles.active_name()}))
        }
        "destinations.set_verdict" => {
            let ip = args["ip"]
                .as_str()
                .ok_or_else(|| invalid("ip is required"))?;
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
                step: None,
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
            let ip = args["ip"]
                .as_str()
                .ok_or_else(|| invalid("ip is required"))?;
            let direction = args["direction"].as_str().unwrap_or("both");
            let secs = args["duration_secs"].as_u64();
            let outcome =
                response::block_ip(ip, direction, secs, env, dry_run).map_err(|r| WriteError {
                    message: r.to_string(),
                    code: r.code(),
                    step: None,
                })?;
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
            let ip = args["ip"]
                .as_str()
                .ok_or_else(|| invalid("ip is required"))?;
            let direction = args["direction"].as_str().unwrap_or("both");
            let outcome = response::unblock_ip(ip, direction, dry_run).map_err(|r| WriteError {
                message: r.to_string(),
                code: r.code(),
                step: None,
            })?;
            let mut v = outcome.to_json();
            v["applied"] = json!(false);
            v["not_applied_because"] = json!(
                "the firewall is changed by the \
                privileged helper, which this build does not ship"
            );
            Ok(v)
        }
        // Revoking needs no privilege: the client list is the Agent's own.
        "pairing.revoke_client" => {
            let id = args["client_id"]
                .as_str()
                .ok_or_else(|| invalid("client_id is required"))?;
            if dry_run {
                // A preview must not consult the store either way round: it
                // says what it would do, and the store is read when it runs.
                return Ok(json!({"would": format!("revoke the paired device {id}"),
                                 "applied": false, "dry_run": true}));
            }
            let client = pairing.revoke(id).map_err(|e| WriteError {
                message: e.to_string(),
                code: e.code(),
                step: None,
            })?;
            Ok(json!({
                "revoked": {"id": client.id, "name": client.name,
                            "role": client.role.as_str(),
                            "fingerprint": client.fingerprint},
                "applied": true,
                // Behaviour 5: revocation removes trust immediately, and the
                // client is GONE from the map rather than flagged — a flag is
                // something a later code path can forget to check. So there
                // is no undo: re-pairing means a new code, typed on the
                // machine, by someone with root.
                "undo": Value::Null,
                "audit": crate::pairing::revocation_audit(&client, actor, now),
            }))
        }
        "capture.pause" | "capture.resume" => {
            let pause = tool == "capture.pause";
            if dry_run {
                return Ok(json!({
                    "would": if pause { "stop recording" } else { "start recording" },
                    "applied": false, "dry_run": true,
                }));
            }
            let h = capture.ok_or(WriteError {
                message: "this process has no capture to change".into(),
                code: "MODULE_DISABLED",
                step: None,
            })?;
            let was = h.is_paused();
            h.set_paused(pause);
            Ok(json!({
                "paused": pause,
                "applied": true,
                // Re-pausing an already-paused Agent is reported rather than
                // hidden: the step succeeded and changed nothing, and a user
                // who pressed pause twice should not be told it worked twice.
                "changed": was != pause,
                "undo": {"tool": if pause { "capture.resume" } else { "capture.pause" },
                         "args": {}},
            }))
        }
        tool if tool.starts_with("geo.")
            || tool.starts_with("privacy.")
            || tool.starts_with("traffic.")
            || tool.starts_with("ml.")
            || tool.starts_with("terminal.")
            || tool.starts_with("checkpoints.")
            || tool.starts_with("canvas.")
            || tool == "rules.set_enabled" =>
        {
            crate::workspace::execute(workspace, tool, args, actor, dry_run).map_err(|message| {
                WriteError {
                    message,
                    code: "SERVICE_ERROR",
                    step: None,
                }
            })
        }
        other => Err(WriteError {
            message: format!("{other} is not a write tool this Agent performs"),
            code: "NOT_FOUND",
            step: None,
        }),
    }
}

/// The gate a step WOULD get, for a client that wants to know before asking.
/// Used by `plan.preview` in the CLI and by tests; the planner computes its
/// own.
pub fn gate_of(st: &WriteState, tool: &str, actor: &str) -> Option<Gate> {
    let f = write_facts(tool)?;
    Some(plan::gate_for(
        st.profiles.active(),
        &f.category,
        f.effect,
        actor,
    ))
}

/// `alerts.set_status`: a human triages a finding.
///
/// The transition rules and the human-only rule for `false_positive` live in
/// `alertcmd`, which every caller goes through — the CLI did, and when this
/// became the second caller the rule turned out never to have been enforced
/// at all. It is enforced there now, not restated here.
pub fn alert_status(
    st: &mut WriteState,
    actor: &str,
    params: &Value,
    now: &str,
) -> Result<Value, WriteError> {
    let id = params["id"]
        .as_str()
        .ok_or_else(|| invalid("id is required"))?
        .to_string();
    let action = params["action"]
        .as_str()
        .and_then(crate::alertcmd::Action::parse)
        .ok_or_else(|| invalid("action must be ack, resolve or false-positive"))?;
    let next = st
        .alerts
        .set_status(&id, action, actor, now)
        .map_err(|e| WriteError {
            message: e.to_string(),
            code: e.code(),
            step: None,
        })?;
    st.audit.append(
        "alert.status",
        &id,
        actor,
        now,
        json!({"to": next["alert"]["status"], "from": next["alert"]["history"]
                   .as_array()
                   .and_then(|h| h.last())
                   .and_then(|h| h["from"].as_str())}),
    );
    // Written through, so the decision survives a restart. A failure here is
    // REPORTED with the new status rather than swallowed: the alert did
    // change in memory, and saying nothing would leave the user believing it
    // was recorded.
    let persisted = match &st.alert_store {
        Some(s) => match s.lock().expect("store").module("alerts").put(&id, &next) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("symbiotd: could not save alert {id}: {e}");
                false
            }
        },
        None => false,
    };
    Ok(json!({"alert": next, "persisted": persisted}))
}

/// `alerts.query` and `alerts.get`.
pub fn alerts_query(st: &WriteState, params: &Value) -> Value {
    let limit = params["limit"].as_u64().unwrap_or(100).min(1000) as usize;
    json!({
        "items": st.alerts.query(
            params["status"].as_str(),
            params["min_severity"].as_u64().map(|v| v as u8),
            params["category"].as_str(),
            limit,
        ),
        "total_held": st.alerts.len(),
    })
}

/// Rebuild the category index after changing an enabled rule. Detection uses this same instance.
pub fn apply_rule_overrides(st: &mut WriteState) {
    let overrides = st.workspace.lock().expect("workspace").data["rule_overrides"].clone();
    let mut rules = st
        .base_rules
        .get_or_insert_with(|| st.rules.rules.clone())
        .clone();
    st.workspace.lock().expect("workspace").rule_baseline =
        rules.iter().map(|r| (r.id.clone(), r.enabled)).collect();
    for r in &mut rules {
        if let Some(v) = overrides[&r.id].as_bool() {
            r.enabled = v;
        }
    }
    let suppressed = std::mem::take(&mut st.rules.suppressed);
    st.rules = crate::rules::RuleSet::new(rules, st.rules.disabled.clone());
    st.rules.suppressed = suppressed;
}
