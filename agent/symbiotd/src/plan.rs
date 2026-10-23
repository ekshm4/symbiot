//! Plans — `03-agent/04-action-executor/plan-confirm-execute`,
//! `destructive-actions` and `dry-run`.
//!
//! P2 lives here: nothing destructive happens without a human saying so, and
//! that is not a setting. Every rule below is a refusal, and the refusals are
//! the feature — a plan executor that is merely usually careful is a plan
//! executor that will one day delete something.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

use crate::profiles::{Gate, Profile};

/// Behaviour 1's cap. A plan a human cannot read is a plan they cannot
/// meaningfully confirm.
pub const MAX_STEPS: usize = 20;

/// Effects, ordered. `Ord` is load-bearing: behaviour 1 of destructive-actions
/// says a step's effect may equal its tool's "or higher", which is only
/// expressible because they are ranked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effect {
    Read,
    Write,
    Destructive,
}

impl Effect {
    pub fn as_str(self) -> &'static str {
        match self {
            Effect::Read => "read",
            Effect::Write => "write",
            Effect::Destructive => "destructive",
        }
    }

    pub fn parse(s: &str) -> Option<Effect> {
        Some(match s {
            "read" => Effect::Read,
            "write" => Effect::Write,
            "destructive" => Effect::Destructive,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanState {
    /// Behaviour 4: a copilot plan. Cannot start.
    Draft,
    Proposed,
    Running,
    AwaitingConfirm,
    /// Behaviour 8: a step failed.
    Paused,
    Done,
    Failed,
    Cancelled,
}

impl PlanState {
    pub fn as_str(self) -> &'static str {
        match self {
            PlanState::Draft => "draft",
            PlanState::Proposed => "proposed",
            PlanState::Running => "running",
            PlanState::AwaitingConfirm => "awaiting_confirm",
            PlanState::Paused => "paused",
            // `action-schema.md` §1 calls it `completed`. It was "done",
            // which the App's own PlanState type does not contain — a typed
            // client would have rejected every finished plan.
            PlanState::Done => "completed",
            PlanState::Failed => "failed",
            PlanState::Cancelled => "cancelled",
        }
    }

    pub fn is_terminal(self) -> bool {
        matches!(self, PlanState::Done | PlanState::Failed | PlanState::Cancelled)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    Pending,
    AwaitingConfirm,
    Running,
    Done,
    Failed,
    Skipped,
    /// dry-run behaviour 2.
    NotPreviewable,
}

impl StepState {
    pub fn as_str(self) -> &'static str {
        match self {
            StepState::Pending => "pending",
            StepState::AwaitingConfirm => "awaiting_confirm",
            StepState::Running => "running",
            // §2 calls it `succeeded`, not "done", for the same reason.
            StepState::Done => "succeeded",
            StepState::Failed => "failed",
            StepState::Skipped => "skipped",
            StepState::NotPreviewable => "not_previewable",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: String,
    /// 1-based, `action-schema.md` §2. The App renders "Step 2 of 3" from it.
    pub index: usize,
    pub tool: String,
    pub args: Value,
    /// §2's plain sentence, and §2's exact call. Both are computed at BUILD
    /// time, not at run time: they are what the human is shown before
    /// deciding, so they cannot wait for the step to run.
    pub description: String,
    pub technical: String,
    pub category: String,
    pub effect: Effect,
    pub reversible: bool,
    pub gate: Gate,
    pub state: StepState,
    pub timeout: Duration,
    pub supports_dry_run: bool,
    /// destructive-actions behaviour 3: the undo handed back by a reversible
    /// step that succeeded.
    pub undo: Option<Value>,
    pub result: Option<Value>,
    pub dry_run_result: Option<Value>,
    pub error: Option<(String, String)>,
}

impl Step {
    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "index": self.index,
            "tool": self.tool,
            "args": self.args,
            // P5: both of these contain text derived from captured data (an
            // address, a program name). They are DATA about what will happen,
            // and the App renders them as text — never as markup and never as
            // an instruction to the reader.
            "description": self.description,
            "technical": self.technical,
            "category": self.category,
            "effect": self.effect.as_str(),
            // destructive-actions behaviour 5: carried into the plan data so
            // the confirm dialog can answer "Can I undo it?" with "No".
            "reversible": self.reversible,
            "gate": self.gate.as_str(),
            "state": self.state.as_str(),
            "timeout_ms": self.timeout.as_millis(),
            "undo": self.undo,
            "result": self.result,
            "dry_run_result": self.dry_run_result,
            // §1's `dry_run` copied onto the step: the App offers Preview only
            // where it would actually answer.
            "dry_run_supported": self.supports_dry_run,
            "error": self.error.as_ref().map(|(c, m)| json!({"code": c, "message": m})),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// Behaviour 1.
    UnknownTool { step: String, tool: String },
    InvalidArgs { step: String, why: String },
    TooManySteps(usize),
    /// destructive-actions behaviour 1.
    EffectLowered { step: String, declared: Effect, tool: Effect },
    /// Behaviour 3.
    DeniedByProfile { step: String, category: String },
    DeniedByActor { step: String, actor: String },
    /// Behaviour 4.
    DraftCannotStart,
    /// Behaviour 6.
    ConfirmNotHuman(String),
    NotAwaitingConfirm,
    NoSuchStep(String),
}

impl PlanError {
    pub fn code(&self) -> &'static str {
        match self {
            PlanError::UnknownTool { .. } => "NOT_FOUND",
            PlanError::DeniedByProfile { .. } => "DENIED_BY_PROFILE",
            PlanError::DeniedByActor { .. } | PlanError::ConfirmNotHuman(_) => "DENIED_BY_ACTOR",
            PlanError::DraftCannotStart => "NEEDS_ADOPT",
            _ => "INVALID_ARGS",
        }
    }

    /// The step the failure is about. Behaviour 1 and 3 both require the step
    /// to be named: "the plan is invalid" tells a user nothing they can fix.
    pub fn step(&self) -> Option<&str> {
        match self {
            PlanError::UnknownTool { step, .. }
            | PlanError::InvalidArgs { step, .. }
            | PlanError::EffectLowered { step, .. }
            | PlanError::DeniedByProfile { step, .. }
            | PlanError::DeniedByActor { step, .. }
            | PlanError::NoSuchStep(step) => Some(step),
            _ => None,
        }
    }
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::UnknownTool { step, tool } => {
                write!(f, "step {step}: no tool {tool}")
            }
            PlanError::InvalidArgs { step, why } => write!(f, "step {step}: {why}"),
            PlanError::TooManySteps(n) => write!(
                f,
                "a plan may have at most {MAX_STEPS} steps, this one has {n}"
            ),
            PlanError::EffectLowered { step, declared, tool } => write!(
                f,
                "step {step} declares effect {} but {} is {}; a step may raise its \
                 effect, never lower it",
                declared.as_str(), step, tool.as_str()
            ),
            PlanError::DeniedByProfile { step, category } => write!(
                f,
                // No code prefix: `code()` carries it, and the App renders
                // the two together — the prefix made every denial read
                // "DENIED_BY_PROFILE: … (DENIED_BY_PROFILE)".
                "step {step} is {category}, which the active profile denies"
            ),
            PlanError::DeniedByActor { step, actor } => write!(
                f,
                "step {step} may not be requested by {actor}"
            ),
            PlanError::DraftCannotStart => write!(
                f,
                "this is a draft from Copilot; a human must adopt it before it can run"
            ),
            PlanError::ConfirmNotHuman(a) => write!(
                f,
                "only a human may confirm a step, not {a}"
            ),
            PlanError::NotAwaitingConfirm => write!(f, "nothing is waiting for confirmation"),
            PlanError::NoSuchStep(s) => write!(f, "no step {s}"),
        }
    }
}

/// What the executor needs to know about a tool. Supplied by the registry so
/// the executor never guesses an effect.
#[derive(Debug, Clone)]
pub struct ToolFacts {
    pub name: String,
    pub category: String,
    pub effect: Effect,
    pub reversible: bool,
    pub timeout: Duration,
    pub supports_dry_run: bool,
    pub input_schema: Value,
    /// A plain sentence for THESE arguments — `action-schema.md` §2's
    /// `step.description`, e.g. "stop this machine talking to 9.9.9.9".
    ///
    /// A function rather than a string because it depends on the args, and a
    /// function POINTER rather than a closure so `ToolFacts` stays `Clone`
    /// and cheap. It lives here because this struct is already "what the
    /// planner needs to know about a tool", and the alternative was teaching
    /// `plan.rs` the tool names — which is the one thing it does not know and
    /// should not learn.
    ///
    /// The confirm dialog has nothing to show without it: a dialog that asks
    /// "are you sure?" about a blank line is not a consent moment.
    pub describe: fn(&str, &Value) -> String,
}

/// The fallback describer: the tool name and its arguments.
///
/// Honest rather than pretty. A step with no better description says exactly
/// what will be called, which is more use to someone deciding than a vague
/// sentence that reads well and tells them nothing.
pub fn describe_generic(tool: &str, args: &Value) -> String {
    format!("{tool} {args}")
}

/// One step as requested.
#[derive(Debug, Clone)]
pub struct StepRequest {
    pub id: String,
    pub tool: String,
    pub args: Value,
    /// A requester may DECLARE an effect. It may only raise.
    pub declared_effect: Option<Effect>,
}

/// Behaviour 2: the gate is the strictest of the profile's mapping, `confirm`
/// for a destructive effect, and the actor's own rule.
///
/// It is a max over three independent sources precisely so that no single one
/// can loosen it. P2 is the second term and it has no exception here: a
/// destructive step is `confirm` under every profile, including a custom one
/// that tried to set the category to auto.
pub fn gate_for(
    profile: &Profile,
    category: &str,
    effect: Effect,
    actor: &str,
) -> Gate {
    let from_profile = profile.gate_for(category);
    let from_effect = if effect == Effect::Destructive { Gate::Confirm } else { Gate::Auto };
    let from_actor = actor_gate(actor, effect);
    from_profile.strictest(from_effect).strictest(from_actor)
}

/// `operator-permissions.md` §1, as a gate.
fn actor_gate(actor: &str, effect: Effect) -> Gate {
    let kind = actor.split(':').next().unwrap_or(actor);
    match (kind, effect) {
        (_, Effect::Read) => Gate::Auto,
        // A human's own write still obeys the profile, which is the first
        // term; the actor adds nothing.
        ("human" | "remote_human", _) => Gate::Auto,
        // Copilot may not write at all.
        ("copilot", _) => Gate::Denied,
        // Operator, coding_agent and remote_operator write only with a
        // confirmation — "always confirm" in the table.
        ("operator" | "coding_agent" | "remote_operator", _) => Gate::Confirm,
        ("rule" | "module", _) => Gate::Denied,
        // An actor nobody listed is denied rather than defaulted.
        _ => Gate::Denied,
    }
}

/// An actor string as `action-schema.md` §4's object.
///
/// `human:ek` becomes `{type: "human", id: "human:ek", display: "ek"}`. The
/// App needs the TYPE to decide whether a plan is an AI proposal that must be
/// marked as one (P3), and it cannot get that from a bare string without
/// re-implementing the split.
pub fn actor_json(actor: &str) -> Value {
    let (kind, name) = match actor.split_once(':') {
        Some((k, n)) => (k, n),
        None => (actor, ""),
    };
    json!({
        "type": kind,
        "id": actor,
        // The person's own name when there is one, else the type. Never
        // empty: the dialog says "Asked by: …" and a blank there reads as a
        // rendering fault rather than as an anonymous actor.
        "display": if name.is_empty() { kind } else { name },
    })
}

#[derive(Debug)]
pub struct Plan {
    pub id: String,
    pub requester: String,
    /// `action-schema.md` §1. Set by the caller after `build`, because the
    /// planner cannot know why a plan was made — and a plan with no title or
    /// goal gives the confirm dialog nothing to put in its header, which is
    /// where a person checks they are approving what they think they are.
    pub title: String,
    pub goal: String,
    pub created: String,
    pub source: String,
    pub profile: String,
    pub alert_id: Option<String>,
    pub state: PlanState,
    pub steps: Vec<Step>,
    pub dry_run: bool,
    /// destructive-actions behaviour 4: the step this plan undoes.
    pub undoes_step: Option<String>,
    /// headless-confirmations behaviour 1: the model, for an AI plan. "The
    /// operator proposed this" is not enough to judge a plan by.
    pub model: Option<String>,
}

impl Plan {
    /// Behaviour 1: validate everything before anything runs, and reject the
    /// WHOLE plan on the first failure naming the step.
    ///
    /// All-or-nothing matters: a partly-valid plan that ran its good steps
    /// would leave the machine in a state the user never agreed to.
    pub fn build(
        id: &str,
        requester: &str,
        requests: &[StepRequest],
        facts: &dyn Fn(&str) -> Option<ToolFacts>,
        profile: &Profile,
        dry_run: bool,
    ) -> Result<Plan, PlanError> {
        if requests.len() > MAX_STEPS {
            return Err(PlanError::TooManySteps(requests.len()));
        }
        let mut steps = Vec::new();
        for r in requests {
            let f = facts(&r.tool).ok_or_else(|| PlanError::UnknownTool {
                step: r.id.clone(),
                tool: r.tool.clone(),
            })?;
            crate::registry::validate_args(&f.input_schema, &r.args, "")
                .map_err(|why| PlanError::InvalidArgs { step: r.id.clone(), why })?;

            // destructive-actions behaviour 1: equal or higher, never lower.
            let effect = match r.declared_effect {
                None => f.effect,
                Some(d) if d >= f.effect => d,
                Some(d) => {
                    return Err(PlanError::EffectLowered {
                        step: r.id.clone(),
                        declared: d,
                        tool: f.effect,
                    })
                }
            };

            let gate = gate_for(profile, &f.category, effect, requester);
            // Behaviour 3: any denied step rejects the plan, and the reason
            // distinguishes the profile from the actor so the user knows
            // which to change.
            if gate == Gate::Denied {
                return Err(if actor_gate(requester, effect) == Gate::Denied {
                    PlanError::DeniedByActor { step: r.id.clone(), actor: requester.to_string() }
                } else {
                    PlanError::DeniedByProfile {
                        step: r.id.clone(),
                        category: f.category.clone(),
                    }
                });
            }

            steps.push(Step {
                id: r.id.clone(),
                index: steps.len() + 1,
                tool: r.tool.clone(),
                args: r.args.clone(),
                description: (f.describe)(&r.tool, &r.args),
                technical: describe_generic(&r.tool, &r.args),
                category: f.category,
                effect,
                reversible: f.reversible,
                // dry-run behaviour 1: a dry run never waits for
                // confirmation, because nothing it does needs permission.
                gate: if dry_run { Gate::Auto } else { gate },
                state: if dry_run && !f.supports_dry_run {
                    StepState::NotPreviewable
                } else {
                    StepState::Pending
                },
                timeout: f.timeout,
                supports_dry_run: f.supports_dry_run,
                undo: None,
                result: None,
                dry_run_result: None,
                error: None,
            });
        }

        // Behaviour 4: a copilot plan is stored as a draft and cannot start.
        let kind = requester.split(':').next().unwrap_or(requester);
        let state = if kind == "copilot" { PlanState::Draft } else { PlanState::Proposed };

        Ok(Plan {
            id: id.to_string(),
            requester: requester.to_string(),
            // Defaults the caller is expected to replace. They are not
            // invented prose: the title falls back to the first step's own
            // description, which is true by construction, and `source`
            // defaults to the most conservative reading of who asked.
            title: steps
                .first()
                .map(|s| s.description.clone())
                .unwrap_or_else(|| "Empty plan".to_string()),
            goal: String::new(),
            created: String::new(),
            source: "user_request".to_string(),
            profile: profile.name.clone(),
            alert_id: None,
            state,
            steps,
            dry_run,
            undoes_step: None,
            model: None,
        })
    }

    /// Behaviour 4: a human adopts a draft, which RE-VALIDATES with the human
    /// as requester — the gates a copilot would have got are not the gates a
    /// human gets, in either direction.
    pub fn adopt(
        &self,
        human: &str,
        facts: &dyn Fn(&str) -> Option<ToolFacts>,
        profile: &Profile,
    ) -> Result<Plan, PlanError> {
        if !matches!(human.split(':').next(), Some("human") | Some("remote_human")) {
            return Err(PlanError::ConfirmNotHuman(human.to_string()));
        }
        let requests: Vec<StepRequest> = self
            .steps
            .iter()
            .map(|s| StepRequest {
                id: s.id.clone(),
                tool: s.tool.clone(),
                args: s.args.clone(),
                declared_effect: Some(s.effect),
            })
            .collect();
        Plan::build(&self.id, human, &requests, facts, profile, self.dry_run)
    }

    /// The plan state as `action-schema.md` §1 defines it.
    ///
    /// The internal `AwaitingConfirm` has no equivalent there, and that is
    /// correct rather than an omission: the contract puts "waiting for a
    /// human" on the STEP (`step.state: awaiting_confirm`, §2), where a
    /// client reads it per step and knows WHICH step is waiting. On the plan
    /// it would say only that something is, which is strictly less.
    ///
    /// So a waiting plan reports where it is in its own lifecycle: `proposed`
    /// before anything has run, `running` once something has. Nothing is
    /// lost; `nextAwaitingStep` in the App reads the step states.
    pub fn contract_state(&self) -> &'static str {
        if self.state != PlanState::AwaitingConfirm {
            return self.state.as_str();
        }
        let started = self.steps.iter().any(|s| {
            matches!(s.state, StepState::Done | StepState::Failed | StepState::Skipped)
        });
        if started { "running" } else { "proposed" }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "title": self.title,
            "goal": self.goal,
            "created": self.created,
            "source": self.source,
            "profile": self.profile,
            "alert_id": self.alert_id,
            // Both spellings: §1 calls it `requested_by` and this Agent has
            // always sent `requester`. Dropping the old one would break the
            // CLI, which reads it; omitting the new one leaves the App
            // without the actor OBJECT it renders provenance from.
            "requester": self.requester,
            "requested_by": actor_json(&self.requester),
            "state": self.contract_state(),
            "dry_run": self.dry_run,
            "undoes_step": self.undoes_step,
            "model": self.model,
            "steps": self.steps.iter().map(Step::to_json).collect::<Vec<_>>(),
        })
    }

    pub fn step(&self, id: &str) -> Option<&Step> {
        self.steps.iter().find(|s| s.id == id)
    }

    /// The first step not yet finished, which is the only one that may run —
    /// behaviour 5's "strictly in order".
    fn next_index(&self) -> Option<usize> {
        self.steps.iter().position(|s| {
            // NotPreviewable is included so `advance` can report it and mark
            // it skipped. Leaving it out made the executor step straight past
            // such a step: it stayed NotPreviewable for ever, nothing was
            // reported, and the UI could not say which steps it failed to
            // preview.
            matches!(
                s.state,
                StepState::Pending | StepState::AwaitingConfirm | StepState::NotPreviewable
            )
        })
    }

    /// Behaviour 6: only `human` or `remote_human` may confirm.
    pub fn confirm(
        &mut self,
        actor: &str,
        step_id: Option<&str>,
        all_remaining_non_destructive: bool,
    ) -> Result<Vec<String>, PlanError> {
        let kind = actor.split(':').next().unwrap_or(actor);
        if !matches!(kind, "human" | "remote_human") {
            return Err(PlanError::ConfirmNotHuman(actor.to_string()));
        }
        let mut confirmed = Vec::new();
        if all_remaining_non_destructive {
            // Behaviour 7: non-destructive pending steps only. A destructive
            // step still needs its own confirmation, which is the entire
            // point of the bulk option being limited.
            for s in self.steps.iter_mut() {
                if matches!(s.state, StepState::Pending | StepState::AwaitingConfirm)
                    && s.effect != Effect::Destructive
                {
                    s.gate = Gate::Auto;
                    s.state = StepState::Pending;
                    confirmed.push(s.id.clone());
                }
            }
            if confirmed.is_empty() {
                return Err(PlanError::NotAwaitingConfirm);
            }
            return Ok(confirmed);
        }

        let idx = match step_id {
            Some(id) => self
                .steps
                .iter()
                .position(|s| s.id == id)
                .ok_or_else(|| PlanError::NoSuchStep(id.to_string()))?,
            None => self.next_index().ok_or(PlanError::NotAwaitingConfirm)?,
        };
        let s = &mut self.steps[idx];
        if !matches!(s.state, StepState::AwaitingConfirm | StepState::Pending) {
            return Err(PlanError::NotAwaitingConfirm);
        }
        s.gate = Gate::Auto;
        s.state = StepState::Pending;
        confirmed.push(s.id.clone());
        Ok(confirmed)
    }

    /// Behaviour 8's continuations.
    pub fn retry_step(&mut self, id: &str) -> Result<(), PlanError> {
        let s = self
            .steps
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| PlanError::NoSuchStep(id.to_string()))?;
        s.state = StepState::Pending;
        s.error = None;
        self.state = PlanState::Running;
        Ok(())
    }

    pub fn skip_step(&mut self, id: &str) -> Result<(), PlanError> {
        let s = self
            .steps
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| PlanError::NoSuchStep(id.to_string()))?;
        s.state = StepState::Skipped;
        self.state = PlanState::Running;
        Ok(())
    }

    pub fn cancel(&mut self) {
        for s in self.steps.iter_mut() {
            if matches!(s.state, StepState::Pending | StepState::AwaitingConfirm) {
                s.state = StepState::Skipped;
            }
        }
        self.state = PlanState::Cancelled;
    }

    /// execution-profiles behaviour 4: re-evaluate the gates of every step
    /// that has NOT executed, immediately.
    ///
    /// Only the un-executed ones: a step that already ran under the old
    /// profile cannot be un-run, and re-gating it would misrepresent what
    /// happened.
    pub fn reevaluate(&mut self, profile: &Profile) -> Vec<String> {
        let mut changed = Vec::new();
        let requester = self.requester.clone();
        for s in self.steps.iter_mut() {
            if !matches!(s.state, StepState::Pending | StepState::AwaitingConfirm) {
                continue;
            }
            let g = gate_for(profile, &s.category, s.effect, &requester);
            if g != s.gate {
                s.gate = g;
                if g == Gate::Confirm {
                    s.state = StepState::AwaitingConfirm;
                }
                changed.push(s.id.clone());
            }
        }
        changed
    }
}

/// What a tool call returns.
#[derive(Debug, Clone)]
pub struct ToolOutcome {
    pub ok: bool,
    pub result: Value,
    /// Set by a reversible tool that succeeded.
    pub undo: Option<Value>,
    pub error: Option<(String, String)>,
    /// How long it took, so behaviour 9's timeout is decided here rather than
    /// by a real clock.
    pub took: Duration,
}

/// Running a plan. The invoker is injected so every rule is testable without
/// anything actually happening to the machine — which is also how dry-run
/// behaviour 3 is proved.
pub struct Run<'a> {
    pub invoke: &'a mut dyn FnMut(&Step, bool) -> ToolOutcome,
}

/// One tick: run as far as the plan can go, stopping at the first gate,
/// failure or end. Returns the state changes for behaviour 10's events.
pub fn advance(plan: &mut Plan, run: &mut Run<'_>) -> Vec<(String, StepState)> {
    let mut changes = Vec::new();
    if plan.state == PlanState::Draft {
        return changes;
    }
    if plan.state.is_terminal() {
        return changes;
    }
    plan.state = PlanState::Running;

    loop {
        let Some(i) = plan.next_index() else { break };
        // Behaviour 5: a confirm gate stops everything after it.
        if plan.steps[i].gate == Gate::Confirm {
            if plan.steps[i].state != StepState::AwaitingConfirm {
                plan.steps[i].state = StepState::AwaitingConfirm;
                changes.push((plan.steps[i].id.clone(), StepState::AwaitingConfirm));
            }
            plan.state = PlanState::AwaitingConfirm;
            return changes;
        }
        if plan.steps[i].state == StepState::NotPreviewable {
            // dry-run behaviour 2: reported and skipped, not failed.
            changes.push((plan.steps[i].id.clone(), StepState::NotPreviewable));
            plan.steps[i].state = StepState::Skipped;
            continue;
        }

        plan.steps[i].state = StepState::Running;
        let dry = plan.dry_run;
        let outcome = {
            let step = &plan.steps[i];
            (run.invoke)(step, dry)
        };
        let s = &mut plan.steps[i];

        // Behaviour 9: over its own timeout is a TIMEOUT failure.
        if outcome.took > s.timeout {
            s.state = StepState::Failed;
            s.error = Some((
                "TIMEOUT".into(),
                format!("{} took longer than {} ms", s.tool, s.timeout.as_millis()),
            ));
            changes.push((s.id.clone(), StepState::Failed));
            plan.state = PlanState::Paused;
            return changes;
        }

        if !outcome.ok {
            s.state = StepState::Failed;
            s.error = outcome.error.clone();
            changes.push((s.id.clone(), StepState::Failed));
            // Behaviour 8: a failure PAUSES rather than aborting, so the
            // human decides whether the rest still makes sense.
            plan.state = PlanState::Paused;
            return changes;
        }

        if dry {
            s.dry_run_result = Some(outcome.result.clone());
        } else {
            s.result = Some(outcome.result.clone());
            // destructive-actions behaviour 3: store the undo on success,
            // and only for a reversible step.
            if s.reversible {
                s.undo = outcome.undo.clone();
            }
        }
        s.state = StepState::Done;
        changes.push((s.id.clone(), StepState::Done));
    }

    plan.state = if plan.steps.iter().any(|s| s.state == StepState::Failed) {
        PlanState::Failed
    } else {
        PlanState::Done
    };
    changes
}

/// destructive-actions behaviour 4: `actions.undo_step` builds a NEW one-step
/// plan from the stored undo, gated like any other plan.
///
/// A new plan rather than a special path, because an undo changes the machine
/// too — and the gate it gets is the gate its own tool and category earn, not
/// an exemption for being an undo.
pub fn undo_plan(
    original: &Plan,
    step_id: &str,
    requester: &str,
    facts: &dyn Fn(&str) -> Option<ToolFacts>,
    profile: &Profile,
    new_id: &str,
) -> Result<Plan, PlanError> {
    let step = original
        .step(step_id)
        .ok_or_else(|| PlanError::NoSuchStep(step_id.to_string()))?;
    let undo = step.undo.clone().ok_or_else(|| PlanError::InvalidArgs {
        step: step_id.to_string(),
        why: "this step recorded no undo, so it cannot be undone".into(),
    })?;
    let tool = undo["tool"].as_str().unwrap_or_default().to_string();
    let args = undo.get("args").cloned().unwrap_or_else(|| json!({}));
    let mut plan = Plan::build(
        new_id,
        requester,
        &[StepRequest { id: format!("{step_id}-undo"), tool, args, declared_effect: None }],
        facts,
        profile,
        false,
    )?;
    plan.undoes_step = Some(step_id.to_string());
    Ok(plan)
}

/// Behaviour 10: one `action/*` event per plan or step state change.
pub fn state_event(plan: &Plan, step: Option<&Step>, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "action",
                  "type": if step.is_some() { "info" } else { "start" },
                  "action": match step {
                      Some(s) => format!("step_{}", s.state.as_str()),
                      None => format!("plan_{}", plan.contract_state()),
                  },
                  "outcome": "success", "module": "action.executor"},
        "action": {"plan_id": plan.id, "state": plan.contract_state(),
                   "step_id": step.map(|s| s.id.clone()),
                   "step_state": step.map(|s| s.state.as_str()),
                   "requester": plan.requester},
        // dry-run behaviour 4: marked in events AND audit.
        "symbiot": {"tags": if plan.dry_run { vec!["dry_run"] } else { vec![] },
                    "dry_run": plan.dry_run},
    })
}
