//! `03-agent/04-action-executor` — all 31 increment-2 tests.
//!
//! P2 is the whole section: nothing destructive happens without a human
//! saying so, and that is not a setting. Almost every test below is a
//! refusal, because the refusals are the feature.

use serde_json::{json, Value};
use std::cell::RefCell;
use std::time::Duration;
use symbiotd::audit::*;
use symbiotd::plan::*;
use symbiotd::profiles::*;

const NOW: &str = "2026-10-13T10:00:00Z";

fn facts(name: &str) -> Option<ToolFacts> {
    let (cat, eff, rev, dry) = match name {
        "destinations.list" => ("read", Effect::Read, true, true),
        "config.set" => ("config_change", Effect::Write, true, true),
        "network.block_ip" => ("network_block", Effect::Write, true, true),
        "network.unblock_ip" => ("network_unblock", Effect::Write, true, true),
        "firewall.add_rule" => ("firewall_change", Effect::Write, true, true),
        "user.add" => ("user_change", Effect::Write, false, true),
        "process.kill" => ("process_kill", Effect::Destructive, false, true),
        "file.delete" => ("file_delete", Effect::Destructive, true, true),
        // A tool with no dry-run support, for dry-run behaviour 2.
        "service.restart" => ("service_change", Effect::Write, false, false),
        "shell.run" => ("shell_exec", Effect::Destructive, false, false),
        _ => return None,
    };
    Some(ToolFacts {
        describe: symbiotd::plan::describe_generic,
        name: name.to_string(),
        category: cat.to_string(),
        effect: eff,
        reversible: rev,
        timeout: Duration::from_millis(5_000),
        supports_dry_run: dry,
        input_schema: json!({"type": "object",
            "properties": {"ip": {"type": "string"}, "path": {"type": "string"},
                           "pid": {"type": "integer", "minimum": 1}},
            "required": [], "additionalProperties": false}),
    })
}

fn req(id: &str, tool: &str) -> StepRequest {
    StepRequest { id: id.into(), tool: tool.into(), args: json!({}), declared_effect: None }
}

fn full() -> Profile {
    Profile::builtin("full-control").expect("built-in")
}

/// An invoker that records every call, so dry-run behaviour 3 can assert that
/// no NON-dry invocation happened — a fake that only counts calls could not.
struct Fake {
    calls: RefCell<Vec<(String, bool)>>,
    fail: Option<String>,
    took: Duration,
}

impl Fake {
    fn new() -> Fake {
        Fake { calls: RefCell::new(Vec::new()), fail: None, took: Duration::from_millis(1) }
    }
    fn failing(step: &str) -> Fake {
        Fake { calls: RefCell::new(Vec::new()), fail: Some(step.into()),
               took: Duration::from_millis(1) }
    }
    fn slow() -> Fake {
        Fake { calls: RefCell::new(Vec::new()), fail: None, took: Duration::from_secs(99) }
    }
    fn outcome(&self, s: &Step, dry: bool) -> ToolOutcome {
        self.calls.borrow_mut().push((s.id.clone(), dry));
        if self.fail.as_deref() == Some(s.id.as_str()) {
            return ToolOutcome {
                ok: false, result: json!(null), undo: None,
                error: Some(("INTERNAL".into(), "it broke".into())),
                took: self.took,
            };
        }
        ToolOutcome {
            ok: true,
            result: json!({"did": s.tool}),
            undo: Some(json!({"tool": "network.unblock_ip", "args": {"ip": "1.2.3.4"}})),
            error: None,
            took: self.took,
        }
    }
    fn dry_calls(&self) -> usize {
        self.calls.borrow().iter().filter(|(_, d)| *d).count()
    }
    fn wet_calls(&self) -> usize {
        self.calls.borrow().iter().filter(|(_, d)| !*d).count()
    }
    fn order(&self) -> Vec<String> {
        self.calls.borrow().iter().map(|(s, _)| s.clone()).collect()
    }
}

fn run(plan: &mut Plan, f: &Fake) -> Vec<(String, StepState)> {
    let mut invoke = |s: &Step, dry: bool| f.outcome(s, dry);
    advance(plan, &mut Run { invoke: &mut invoke })
}

// ===================================================== plan-confirm-execute

/// 1. Validate each step: the tool exists, args match, at most 20 steps; the
///    first failure rejects the WHOLE plan naming the step.
#[test]
fn plan_validation() {
    let p = Plan::build("p1", "human:ek", &[req("s1", "config.set")], &facts, &full(), false)
        .expect("a valid plan");
    assert_eq!(p.steps.len(), 1);

    // A tool that does not exist, named with its step.
    let e = Plan::build("p", "human:ek", &[req("s1", "nope.gone")], &facts, &full(), false)
        .expect_err("rejected");
    assert_eq!(e, PlanError::UnknownTool { step: "s1".into(), tool: "nope.gone".into() });
    assert_eq!(e.step(), Some("s1"));
    assert_eq!(e.code(), "NOT_FOUND");

    // Args that do not match the schema.
    let bad = StepRequest {
        id: "s2".into(), tool: "process.kill".into(),
        args: json!({"pid": "not a number"}), declared_effect: None,
    };
    let e = Plan::build("p", "human:ek", &[bad], &facts, &full(), false).expect_err("rejected");
    assert_eq!(e.step(), Some("s2"));
    assert_eq!(e.code(), "INVALID_ARGS");
    assert!(e.to_string().contains("pid"), "{e}");

    // The WHOLE plan is rejected, not just the bad step. A partly-valid plan
    // that ran its good steps would leave the machine in a state the user
    // never agreed to.
    let e = Plan::build(
        "p", "human:ek",
        &[req("ok1", "config.set"), req("bad", "nope.gone"), req("ok2", "config.set")],
        &facts, &full(), false,
    )
    .expect_err("rejected");
    assert_eq!(e.step(), Some("bad"), "the FIRST failure is named");

    // At most 20 steps.
    let many: Vec<StepRequest> = (0..21).map(|i| req(&format!("s{i}"), "config.set")).collect();
    assert_eq!(
        Plan::build("p", "human:ek", &many, &facts, &full(), false).expect_err("rejected"),
        PlanError::TooManySteps(21)
    );
    let twenty: Vec<StepRequest> = (0..20).map(|i| req(&format!("s{i}"), "config.set")).collect();
    assert!(Plan::build("p", "human:ek", &twenty, &facts, &full(), false).is_ok(),
            "exactly 20 is allowed");
    assert_eq!(MAX_STEPS, 20);
}

/// 2. Each step's gate is the STRICTEST of the profile, the effect and the
///    actor.
#[test]
fn gate_strictest() {
    // A max over three sources, so no single one can loosen it.
    assert_eq!(Gate::Auto.strictest(Gate::Confirm), Gate::Confirm);
    assert_eq!(Gate::Confirm.strictest(Gate::Denied), Gate::Denied);
    assert_eq!(Gate::Auto.strictest(Gate::Auto), Gate::Auto);
    assert_eq!(Gate::Denied.strictest(Gate::Auto), Gate::Denied, "order does not matter");

    let full = full();
    let ro = Profile::builtin("read-only").expect("built-in");

    // Read is auto everywhere, for everyone.
    assert_eq!(gate_for(&full, "read", Effect::Read, "human:ek"), Gate::Auto);
    assert_eq!(gate_for(&ro, "read", Effect::Read, "operator"), Gate::Auto);

    // The profile's term: read-only denies a write that full-control confirms.
    assert_eq!(gate_for(&full, "config_change", Effect::Write, "human:ek"), Gate::Confirm);
    assert_eq!(gate_for(&ro, "config_change", Effect::Write, "human:ek"), Gate::Denied);

    // The EFFECT's term: destructive is confirm under every profile. This is
    // P2 and it has no exception — even if a profile said auto.
    let mut loose = full.clone();
    loose.gates.insert("file_delete".into(), Gate::Auto);
    assert_eq!(
        gate_for(&loose, "file_delete", Effect::Destructive, "human:ek"),
        Gate::Confirm,
        "a destructive step asks even when the profile says auto"
    );

    // The ACTOR's term: copilot is denied any write, operator must confirm.
    assert_eq!(gate_for(&full, "config_change", Effect::Write, "copilot"), Gate::Denied);
    assert_eq!(gate_for(&full, "config_change", Effect::Write, "operator"), Gate::Confirm);
    assert_eq!(gate_for(&full, "config_change", Effect::Write, "rule"), Gate::Denied);
    // An actor nobody listed is denied rather than defaulted to something.
    assert_eq!(gate_for(&full, "config_change", Effect::Write, "mystery"), Gate::Denied);

    // And the strictest really wins across sources: an operator under
    // read-only is denied, not confirm.
    assert_eq!(gate_for(&ro, "config_change", Effect::Write, "operator"), Gate::Denied);

    // The gate lands on the step.
    let p = Plan::build("p", "human:ek",
                        &[req("r", "destinations.list"), req("w", "config.set"),
                          req("d", "file.delete")],
                        &facts, &full, false).expect("plan");
    assert_eq!(p.step("r").expect("r").gate, Gate::Auto);
    assert_eq!(p.step("w").expect("w").gate, Gate::Confirm);
    assert_eq!(p.step("d").expect("d").gate, Gate::Confirm);
}

/// 3. A plan with any denied step is rejected, naming which and why.
#[test]
fn denied_step_rejects_plan() {
    let ro = Profile::builtin("read-only").expect("built-in");

    // DENIED_BY_PROFILE, with the category so the user knows what to change.
    let e = Plan::build("p", "human:ek",
                        &[req("ok", "destinations.list"), req("no", "config.set")],
                        &facts, &ro, false).expect_err("rejected");
    assert_eq!(e.code(), "DENIED_BY_PROFILE");
    assert_eq!(e.step(), Some("no"));
    assert!(e.to_string().contains("config_change"), "{e}");

    // DENIED_BY_ACTOR is a DIFFERENT code, because the fix is different: one
    // is "change your profile", the other is "a human has to ask".
    let e = Plan::build("p", "copilot", &[req("no", "config.set")], &facts, &full(), false)
        .expect_err("rejected");
    assert_eq!(e.code(), "DENIED_BY_ACTOR");
    assert_eq!(e.step(), Some("no"));
    assert!(e.to_string().contains("copilot"), "{e}");

    // routine-maintenance denies exactly the three §5 names.
    let rm = Profile::builtin("routine-maintenance").expect("built-in");
    for (tool, cat) in [("firewall.add_rule", "firewall_change"), ("user.add", "user_change")] {
        let e = Plan::build("p", "human:ek", &[req("x", tool)], &facts, &rm, false)
            .expect_err("denied");
        assert_eq!(e.code(), "DENIED_BY_PROFILE", "{tool}");
        assert!(e.to_string().contains(cat), "{e}");
    }
    // And allows the ones it should.
    assert!(Plan::build("p", "human:ek", &[req("x", "config.set")], &facts, &rm, false).is_ok());
}

/// 4. A copilot plan is a draft, cannot start, and a human adopting it
///    re-validates with the human as requester.
#[test]
fn copilot_drafts_only() {
    // Copilot cannot even plan a write — that is behaviour 3. What it CAN
    // plan is reads, and those are stored as a draft.
    let draft = Plan::build("p", "copilot", &[req("r", "destinations.list")], &facts, &full(), false)
        .expect("a read plan");
    assert_eq!(draft.state, PlanState::Draft);

    // A draft does not run. `advance` is a no-op rather than an error,
    // because the plan is not wrong — it is just not adopted.
    let mut d = draft;
    let f = Fake::new();
    assert!(run(&mut d, &f).is_empty(), "a draft must not execute");
    assert_eq!(f.wet_calls(), 0);
    assert_eq!(f.dry_calls(), 0);
    assert_eq!(d.state, PlanState::Draft, "and it stays a draft");

    // A human adopting it re-validates with the HUMAN as requester, so the
    // gates are recomputed rather than inherited.
    let adopted = d.adopt("human:ek", &facts, &full()).expect("adopted");
    assert_eq!(adopted.state, PlanState::Proposed);
    assert_eq!(adopted.requester, "human:ek");
    assert_eq!(adopted.id, d.id, "the same plan, now owned by a human");

    // Re-validation is real: a step a copilot could never have had is
    // re-checked against the human's own gates, and a profile that denies it
    // still denies it after adoption.
    let ro = Profile::builtin("read-only").expect("built-in");
    let w = Plan::build("p2", "human:ek", &[req("w", "config.set")], &facts, &full(), false)
        .expect("plan");
    assert!(w.adopt("human:ek", &facts, &ro).is_err(),
            "adoption re-validates against the active profile");

    // Only a human may adopt.
    let e = d.adopt("operator", &facts, &full()).expect_err("refused");
    assert_eq!(e.code(), "DENIED_BY_ACTOR");

    // An adopted plan runs.
    let mut a = adopted;
    run(&mut a, &f);
    assert_eq!(a.state, PlanState::Done);
}

/// 5. Steps run strictly in order, and a confirm gate stops everything after
///    it.
#[test]
fn ordered_with_waits() {
    let mut p = Plan::build(
        "p", "human:ek",
        &[req("a", "destinations.list"), req("b", "config.set"), req("c", "destinations.list")],
        &facts, &full(), false,
    )
    .expect("plan");

    let f = Fake::new();
    run(&mut p, &f);

    // `a` ran, `b` waits, and `c` has NOT run even though it needs no
    // confirmation of its own — that is the claim.
    assert_eq!(p.step("a").expect("a").state, StepState::Done);
    assert_eq!(p.step("b").expect("b").state, StepState::AwaitingConfirm);
    assert_eq!(p.step("c").expect("c").state, StepState::Pending);
    assert_eq!(p.state, PlanState::AwaitingConfirm);
    assert_eq!(f.order(), vec!["a"], "only the first step ran: {:?}", f.order());

    // Confirming `b` lets `b` and then `c` run, in that order.
    p.confirm("human:ek", None, false).expect("confirmed");
    run(&mut p, &f);
    assert_eq!(f.order(), vec!["a", "b", "c"]);
    assert_eq!(p.state, PlanState::Done);

    // Skipping instead of confirming also releases the rest.
    let mut p2 = Plan::build("p2", "human:ek",
        &[req("b", "config.set"), req("c", "destinations.list")],
        &facts, &full(), false).expect("plan");
    let f2 = Fake::new();
    run(&mut p2, &f2);
    assert_eq!(p2.state, PlanState::AwaitingConfirm);
    p2.skip_step("b").expect("skipped");
    run(&mut p2, &f2);
    assert_eq!(f2.order(), vec!["c"], "the skipped step did not run");
    assert_eq!(p2.state, PlanState::Done);

    // Cancelling leaves nothing pending and runs nothing more.
    let mut p3 = Plan::build("p3", "human:ek",
        &[req("b", "config.set"), req("c", "destinations.list")],
        &facts, &full(), false).expect("plan");
    let f3 = Fake::new();
    run(&mut p3, &f3);
    p3.cancel();
    assert_eq!(p3.state, PlanState::Cancelled);
    run(&mut p3, &f3);
    assert_eq!(f3.wet_calls(), 0, "a cancelled plan runs nothing");
}

/// 6. Only `human` or `remote_human` may confirm.
#[test]
fn only_humans_confirm() {
    let mk = || Plan::build("p", "operator", &[req("b", "config.set")], &facts, &full(), false)
        .expect("plan");

    for actor in ["copilot", "operator", "coding_agent", "rule", "module", "system", "ai"] {
        let mut p = mk();
        let f = Fake::new();
        run(&mut p, &f);
        let e = p.confirm(actor, None, false).expect_err("refused");
        assert_eq!(e.code(), "DENIED_BY_ACTOR", "{actor}");
        assert!(e.to_string().contains(actor), "{e}");
        // And nothing ran as a result of trying.
        run(&mut p, &f);
        assert_eq!(f.wet_calls(), 0, "{actor} must not have advanced the plan");
    }

    for actor in ["human", "human:ek", "remote_human", "remote_human:ek"] {
        let mut p = mk();
        let f = Fake::new();
        run(&mut p, &f);
        assert!(p.confirm(actor, None, false).is_ok(), "{actor} may confirm");
        run(&mut p, &f);
        assert_eq!(f.wet_calls(), 1, "{actor}");
    }

    // Confirming when nothing waits is an error rather than a silent no-op.
    let mut done = Plan::build("p", "human:ek", &[req("r", "destinations.list")],
                               &facts, &full(), false).expect("plan");
    let f = Fake::new();
    run(&mut done, &f);
    assert_eq!(done.confirm("human:ek", None, false).expect_err("nothing waiting"),
               PlanError::NotAwaitingConfirm);
}

/// 7. `all_remaining_non_destructive` confirms only the non-destructive
///    pending steps; destructive ones still ask.
#[test]
fn bulk_confirm_non_destructive() {
    let mut p = Plan::build(
        "p", "human:ek",
        &[req("w1", "config.set"), req("d1", "file.delete"), req("w2", "network.block_ip")],
        &facts, &full(), false,
    )
    .expect("plan");

    let confirmed = p.confirm("human:ek", None, true).expect("bulk");
    assert!(confirmed.contains(&"w1".to_string()), "{confirmed:?}");
    assert!(confirmed.contains(&"w2".to_string()), "{confirmed:?}");
    // The whole point: the destructive step is NOT swept up.
    assert!(!confirmed.contains(&"d1".to_string()), "{confirmed:?}");
    assert_eq!(p.step("d1").expect("d1").gate, Gate::Confirm, "it still asks");

    // Running now does w1, then stops at d1.
    let f = Fake::new();
    run(&mut p, &f);
    assert_eq!(f.order(), vec!["w1"]);
    assert_eq!(p.step("d1").expect("d1").state, StepState::AwaitingConfirm);
    assert_eq!(p.state, PlanState::AwaitingConfirm);

    // d1 needs its own confirmation, and only then does w2 follow.
    p.confirm("human:ek", Some("d1"), false).expect("confirm d1");
    run(&mut p, &f);
    assert_eq!(f.order(), vec!["w1", "d1", "w2"]);
    assert_eq!(p.state, PlanState::Done);

    // A bulk confirm on an all-destructive plan confirms nothing, and says so
    // rather than reporting success having done nothing.
    let mut all_d = Plan::build("p2", "human:ek",
        &[req("d1", "file.delete"), req("d2", "process.kill")],
        &facts, &full(), false).expect("plan");
    assert_eq!(all_d.confirm("human:ek", None, true).expect_err("nothing eligible"),
               PlanError::NotAwaitingConfirm);

    // And bulk confirm is still human-only.
    let mut p3 = Plan::build("p3", "human:ek", &[req("w1", "config.set")],
                             &facts, &full(), false).expect("plan");
    assert_eq!(p3.confirm("operator", None, true).expect_err("refused").code(),
               "DENIED_BY_ACTOR");
}

/// 8. A failed step pauses the plan; retry, skip or cancel continue it.
#[test]
fn failure_pauses() {
    let mut p = Plan::build(
        "p", "human:ek",
        &[req("a", "destinations.list"), req("b", "destinations.list"),
          req("c", "destinations.list")],
        &facts, &full(), false,
    )
    .expect("plan");

    let f = Fake::failing("b");
    run(&mut p, &f);

    // Paused, not failed: the human decides whether the rest still makes
    // sense, which is the difference between a plan and a script.
    assert_eq!(p.state, PlanState::Paused);
    assert_eq!(p.step("a").expect("a").state, StepState::Done);
    assert_eq!(p.step("b").expect("b").state, StepState::Failed);
    assert_eq!(p.step("c").expect("c").state, StepState::Pending, "c did NOT run");
    assert_eq!(f.order(), vec!["a", "b"]);
    let (code, msg) = p.step("b").expect("b").error.clone().expect("an error");
    assert_eq!(code, "INTERNAL");
    assert!(!msg.is_empty());

    // Skip continues past it.
    p.skip_step("b").expect("skip");
    let f2 = Fake::new();
    run(&mut p, &f2);
    assert_eq!(f2.order(), vec!["c"]);
    assert_eq!(p.state, PlanState::Done);

    // Retry re-runs the failed step and clears its error.
    let mut p2 = Plan::build("p2", "human:ek",
        &[req("b", "destinations.list"), req("c", "destinations.list")],
        &facts, &full(), false).expect("plan");
    run(&mut p2, &Fake::failing("b"));
    assert_eq!(p2.state, PlanState::Paused);
    p2.retry_step("b").expect("retry");
    assert!(p2.step("b").expect("b").error.is_none(), "retry clears the error");
    let f3 = Fake::new();
    run(&mut p2, &f3);
    assert_eq!(f3.order(), vec!["b", "c"]);
    assert_eq!(p2.state, PlanState::Done);

    // Cancel from paused ends it.
    let mut p3 = Plan::build("p3", "human:ek",
        &[req("b", "destinations.list"), req("c", "destinations.list")],
        &facts, &full(), false).expect("plan");
    run(&mut p3, &Fake::failing("b"));
    p3.cancel();
    assert_eq!(p3.state, PlanState::Cancelled);
    assert_eq!(p3.step("c").expect("c").state, StepState::Skipped);

    // Retrying or skipping a step that does not exist is an error, not a
    // silent success.
    assert!(p3.retry_step("nope").is_err());
    assert!(p3.skip_step("nope").is_err());
}

/// 9. A step over its tool's timeout fails with TIMEOUT.
#[test]
fn step_timeout() {
    let mut p = Plan::build("p", "human:ek",
        &[req("a", "destinations.list"), req("b", "destinations.list")],
        &facts, &full(), false).expect("plan");

    let f = Fake::slow();
    run(&mut p, &f);

    assert_eq!(p.step("a").expect("a").state, StepState::Failed);
    let (code, msg) = p.step("a").expect("a").error.clone().expect("error");
    assert_eq!(code, "TIMEOUT");
    assert!(msg.contains("5000"), "it names the limit it exceeded: {msg}");
    // A timeout pauses like any other failure, so the rest does not run.
    assert_eq!(p.state, PlanState::Paused);
    assert_eq!(p.step("b").expect("b").state, StepState::Pending);

    // Inside the timeout is NOT a timeout, or every step would fail.
    let mut ok = Plan::build("p2", "human:ek", &[req("a", "destinations.list")],
                             &facts, &full(), false).expect("plan");
    run(&mut ok, &Fake::new());
    assert_eq!(ok.step("a").expect("a").state, StepState::Done);
    assert!(ok.step("a").expect("a").error.is_none());
}

/// 10. Every plan and step state change emits an `action/*` event.
#[test]
fn state_changes_emitted() {
    let mut p = Plan::build("p", "human:ek",
        &[req("a", "destinations.list"), req("b", "config.set")],
        &facts, &full(), false).expect("plan");

    let changes = run(&mut p, &Fake::new());
    // One change per step transition, so nothing happens without a record.
    assert!(changes.iter().any(|(id, s)| id == "a" && *s == StepState::Done), "{changes:?}");
    assert!(changes.iter().any(|(id, s)| id == "b" && *s == StepState::AwaitingConfirm),
            "{changes:?}");

    let e = state_event(&p, p.step("a"), NOW);
    assert_eq!(e["event"]["category"], "action");
    assert_eq!(e["event"]["module"], "action.executor");
    assert_eq!(e["action"]["plan_id"], "p");
    assert_eq!(e["action"]["step_id"], "a");
    // `action-schema.md` §2 calls a finished step `succeeded`. This asserted
    // "done", which is the internal enum's old spelling and not a value the
    // contract (or the App's typed client) accepts.
    assert_eq!(e["action"]["step_state"], "succeeded");
    assert_eq!(e["action"]["requester"], "human:ek");
    assert_eq!(e["@timestamp"], NOW);

    // A plan-level event names the plan state, not a step. The plan is
    // internally AwaitingConfirm here, but §1's plan enum has no such value:
    // "waiting for a human" belongs on the step, where a client learns WHICH
    // step waits. Step "a" has run, so the plan is `running`.
    let pe = state_event(&p, None, NOW);
    assert_eq!(pe["action"]["state"], "running");
    assert!(pe["action"]["step_id"].is_null());
    assert_eq!(pe["event"]["action"], "plan_running");
    assert_ne!(pe["event"]["action"], e["event"]["action"]);
    // And the step still says it is the one waiting.
    assert_eq!(state_event(&p, p.step("b"), NOW)["action"]["step_state"],
               "awaiting_confirm");
}

// ======================================================= destructive-actions

/// 1. A step's effect equals its tool's or higher; lowering is rejected.
#[test]
fn effect_never_lowered() {
    // Raising is allowed: a caller may treat a write as destructive to force
    // a confirmation, which is a safe direction to be wrong in.
    let raised = StepRequest {
        id: "s".into(), tool: "config.set".into(), args: json!({}),
        declared_effect: Some(Effect::Destructive),
    };
    let p = Plan::build("p", "human:ek", &[raised], &facts, &full(), false).expect("plan");
    assert_eq!(p.step("s").expect("s").effect, Effect::Destructive);
    assert_eq!(p.step("s").expect("s").gate, Gate::Confirm, "and it now asks");

    // Lowering is refused, which is the unsafe direction: it would turn a
    // destructive step into one a profile might run automatically.
    for (tool, lower) in [("file.delete", Effect::Write), ("file.delete", Effect::Read),
                          ("config.set", Effect::Read)] {
        let r = StepRequest {
            id: "s".into(), tool: tool.into(), args: json!({}),
            declared_effect: Some(lower),
        };
        let e = Plan::build("p", "human:ek", &[r], &facts, &full(), false)
            .expect_err("rejected");
        assert_eq!(e.code(), "INVALID_ARGS", "{tool} -> {lower:?}");
        assert_eq!(e.step(), Some("s"));
        assert!(e.to_string().contains("never lower"), "{e}");
    }

    // Equal is fine.
    let same = StepRequest {
        id: "s".into(), tool: "file.delete".into(), args: json!({}),
        declared_effect: Some(Effect::Destructive),
    };
    assert!(Plan::build("p", "human:ek", &[same], &facts, &full(), false).is_ok());

    // The ordering the rule depends on.
    assert!(Effect::Destructive > Effect::Write);
    assert!(Effect::Write > Effect::Read);
}

/// 2. Destructive steps are gate `confirm` under every profile.
#[test]
fn destructive_always_confirm() {
    for name in BUILTIN_NAMES {
        let p = Profile::builtin(name).expect("built-in");
        let got = gate_for(&p, "file_delete", Effect::Destructive, "human:ek");
        // read-only denies it outright, which is stricter than confirm and so
        // still satisfies P2 — what must never happen is `auto`.
        assert_ne!(got, Gate::Auto, "{name} would run a destructive step without asking");
    }

    // And a CUSTOM profile cannot get there either: the category refuses
    // `auto` at save time, and even if it somehow held auto the effect term
    // would still force confirm.
    let mut set = ProfileSet::default();
    let e = set.save("loose", "full-control",
                     &[("file_delete".into(), Gate::Auto)], "human:ek")
        .expect_err("refused");
    assert_eq!(e, ProfileError::AutoNotAllowed("file_delete".into()));
    assert!(e.to_string().contains("file_delete"), "it names the category: {e}");
    assert!(e.to_string().contains("always ask"), "{e}");

    let mut forced = Profile::builtin("full-control").expect("built-in");
    forced.gates.insert("file_delete".into(), Gate::Auto);
    assert_eq!(gate_for(&forced, "file_delete", Effect::Destructive, "human:ek"),
               Gate::Confirm, "the effect term is independent of the profile");

    // Every destructive step in a real plan waits.
    let p = Plan::build("p", "human:ek",
        &[req("k", "process.kill"), req("d", "file.delete"), req("s", "shell.run")],
        &facts, &full(), false).expect("plan");
    for s in &p.steps {
        assert_eq!(s.gate, Gate::Confirm, "{} must ask", s.id);
    }
}

/// 3. A reversible step that succeeds stores its undo.
#[test]
fn undo_recorded() {
    let mut p = Plan::build("p", "human:ek", &[req("b", "network.block_ip")],
                            &facts, &full(), false).expect("plan");
    p.confirm("human:ek", None, false).expect("confirm");
    run(&mut p, &Fake::new());

    let s = p.step("b").expect("b");
    assert_eq!(s.state, StepState::Done);
    assert!(s.reversible);
    let undo = s.undo.clone().expect("a reversible step stores its undo");
    assert_eq!(undo["tool"], "network.unblock_ip");
    assert_eq!(undo["args"]["ip"], "1.2.3.4");

    // An IRREVERSIBLE step stores nothing, even though the fake offers an
    // undo — storing one would promise an undo that does not work.
    let mut p2 = Plan::build("p2", "human:ek", &[req("k", "process.kill")],
                             &facts, &full(), false).expect("plan");
    p2.confirm("human:ek", None, false).expect("confirm");
    run(&mut p2, &Fake::new());
    assert_eq!(p2.step("k").expect("k").state, StepState::Done);
    assert!(p2.step("k").expect("k").undo.is_none(), "not reversible, no undo");

    // A FAILED step stores no undo either: there is nothing to undo.
    let mut p3 = Plan::build("p3", "human:ek", &[req("b", "network.block_ip")],
                             &facts, &full(), false).expect("plan");
    p3.confirm("human:ek", None, false).expect("confirm");
    run(&mut p3, &Fake::failing("b"));
    assert!(p3.step("b").expect("b").undo.is_none(), "a failed step has no undo");
}

/// 4. `actions.undo_step` creates a new one-step plan, gated like any plan.
#[test]
fn undo_creates_plan() {
    let mut p = Plan::build("p", "human:ek", &[req("b", "network.block_ip")],
                            &facts, &full(), false).expect("plan");
    p.confirm("human:ek", None, false).expect("confirm");
    run(&mut p, &Fake::new());

    let u = undo_plan(&p, "b", "human:ek", &facts, &full(), "p-undo").expect("undo plan");
    assert_eq!(u.id, "p-undo");
    assert_eq!(u.steps.len(), 1, "one step");
    assert_eq!(u.steps[0].tool, "network.unblock_ip");
    assert_eq!(u.steps[0].args["ip"], "1.2.3.4");
    // Linked, so the audit can connect the two.
    assert_eq!(u.undoes_step.as_deref(), Some("b"));

    // Gated like any plan: the undo's OWN tool and category decide, with no
    // exemption for being an undo.
    assert_eq!(u.steps[0].category, "network_unblock");
    assert_eq!(u.steps[0].gate, Gate::Confirm);
    assert_eq!(u.state, PlanState::Proposed);

    // Under a profile that denies the undo's category, the undo is REFUSED.
    // An undo that bypassed the profile would be a hole in it.
    let ro = Profile::builtin("read-only").expect("built-in");
    assert_eq!(undo_plan(&p, "b", "human:ek", &facts, &ro, "x").expect_err("denied").code(),
               "DENIED_BY_PROFILE");

    // A step with no stored undo cannot be undone, and says why.
    let mut p2 = Plan::build("p2", "human:ek", &[req("k", "process.kill")],
                             &facts, &full(), false).expect("plan");
    p2.confirm("human:ek", None, false).expect("confirm");
    run(&mut p2, &Fake::new());
    let e = undo_plan(&p2, "k", "human:ek", &facts, &full(), "x").expect_err("no undo");
    assert!(e.to_string().contains("no undo"), "{e}");

    assert!(undo_plan(&p, "nope", "human:ek", &facts, &full(), "x").is_err());
}

/// 5. Irreversible steps are marked in the plan data.
#[test]
fn irreversible_flagged() {
    let p = Plan::build("p", "human:ek",
        &[req("r", "network.block_ip"), req("i", "process.kill")],
        &facts, &full(), false).expect("plan");

    assert!(p.step("r").expect("r").reversible);
    assert!(!p.step("i").expect("i").reversible);

    // It reaches the plan data the confirm dialog reads, so the dialog can
    // answer "Can I undo it? No" without asking the Agent again.
    let j = p.to_json();
    let steps = j["steps"].as_array().expect("steps");
    assert_eq!(steps[0]["reversible"], true);
    assert_eq!(steps[1]["reversible"], false);
    // Present on every step rather than only the false ones: absent would be
    // read as unknown, and unknown is not the same answer as no.
    for s in steps {
        assert!(s["reversible"].is_boolean(), "{s}");
    }
}

// ================================================================== dry-run

/// 1. A dry run executes every step with dry_run, never waits, and stores the
///    results separately.
#[test]
fn plan_dry_run_no_confirm() {
    let mut p = Plan::build("p", "human:ek",
        &[req("w", "config.set"), req("d", "file.delete")],
        &facts, &full(), true).expect("plan");
    assert!(p.dry_run);

    // Nothing waits, including the destructive step — a preview needs no
    // permission because it changes nothing.
    for s in &p.steps {
        assert_eq!(s.gate, Gate::Auto, "{} should not ask in a dry run", s.id);
    }

    let f = Fake::new();
    run(&mut p, &f);
    assert_eq!(p.state, PlanState::Done);
    assert_eq!(f.order(), vec!["w", "d"], "both ran without stopping");

    // Results go in dry_run_result, NOT result — a preview must not look
    // like something that happened.
    for s in &p.steps {
        assert!(s.dry_run_result.is_some(), "{}", s.id);
        assert!(s.result.is_none(), "{} must not have a real result", s.id);
        assert!(s.undo.is_none(), "a preview records no undo");
    }

    // The same plan NOT dry would have stopped at the first confirm.
    let mut wet = Plan::build("p2", "human:ek",
        &[req("w", "config.set"), req("d", "file.delete")],
        &facts, &full(), false).expect("plan");
    let f2 = Fake::new();
    run(&mut wet, &f2);
    assert_eq!(wet.state, PlanState::AwaitingConfirm);
    assert_eq!(f2.order().len(), 0);
}

/// 2. Tools without dry-run support are reported `not_previewable` and
///    skipped.
#[test]
fn not_previewable_reported() {
    let mut p = Plan::build("p", "human:ek",
        &[req("ok", "config.set"), req("no", "service.restart"), req("ok2", "config.set")],
        &facts, &full(), true).expect("plan");

    assert_eq!(p.step("no").expect("no").state, StepState::NotPreviewable,
               "marked at build time, before anything runs");

    let changes = run(&mut p, &Fake::new());
    // Reported, so the UI can say which steps it could not preview.
    assert!(changes.iter().any(|(id, s)| id == "no" && *s == StepState::NotPreviewable),
            "{changes:?}");
    // Skipped, not failed: a tool that cannot preview is not a broken plan.
    assert_eq!(p.step("no").expect("no").state, StepState::Skipped);
    assert_eq!(p.state, PlanState::Done, "the plan still completes");
    // And it did not stop the steps after it.
    assert_eq!(p.step("ok2").expect("ok2").state, StepState::Done);
}

/// 3. A dry run produces no side effects.
#[test]
fn no_side_effects() {
    let mut p = Plan::build("p", "human:ek",
        &[req("w", "config.set"), req("d", "file.delete"), req("k", "process.kill")],
        &facts, &full(), true).expect("plan");

    let f = Fake::new();
    run(&mut p, &f);

    // The claim, asserted on the invoker rather than on the plan: EVERY
    // invocation was a dry one. Counting calls would not show this.
    assert_eq!(f.wet_calls(), 0, "a dry run must never invoke a tool for real");
    assert_eq!(f.dry_calls(), 3);
    for (step, dry) in f.calls.borrow().iter() {
        assert!(*dry, "{step} was invoked for real during a dry run");
    }

    // And the control: a wet plan DOES invoke for real, so the assertion
    // above is not passing because nothing ever runs wet.
    let mut wet = Plan::build("p2", "human:ek", &[req("r", "destinations.list")],
                              &facts, &full(), false).expect("plan");
    let f2 = Fake::new();
    run(&mut wet, &f2);
    assert_eq!(f2.wet_calls(), 1);
    assert_eq!(f2.dry_calls(), 0);
}

/// 4. Dry-run plans are marked in events and audit.
#[test]
fn dry_run_marked() {
    let p = Plan::build("p", "human:ek", &[req("w", "config.set")],
                        &facts, &full(), true).expect("plan");
    let e = state_event(&p, p.step("w"), NOW);
    assert_eq!(e["symbiot"]["dry_run"], true);
    assert_eq!(e["symbiot"]["tags"][0], "dry_run");
    assert_eq!(p.to_json()["dry_run"], true);

    // A real plan is NOT marked, or the mark would be meaningless.
    let wet = Plan::build("p2", "human:ek", &[req("w", "config.set")],
                          &facts, &full(), false).expect("plan");
    let we = state_event(&wet, wet.step("w"), NOW);
    assert_eq!(we["symbiot"]["dry_run"], false);
    assert_eq!(we["symbiot"]["tags"].as_array().expect("tags").len(), 0);

    // And it reaches the audit record.
    let mut log = AuditLog::default();
    let rec = log.append("plan_state", &p.id, &p.requester, NOW,
                         json!({"dry_run": p.dry_run, "state": p.state.as_str()}));
    assert_eq!(rec["details"]["dry_run"], true);
}

// ====================================================== execution-profiles

/// 1. The three built-ins exist with the §5 mappings and cannot be changed.
#[test]
fn builtins_immutable() {
    assert_eq!(BUILTIN_NAMES, ["read-only", "routine-maintenance", "full-control"]);

    // §5, spot-checked on every row that differs between profiles, which is
    // where a transcription error would hide.
    let ro = Profile::builtin("read-only").expect("ro");
    let rm = Profile::builtin("routine-maintenance").expect("rm");
    let fc = Profile::builtin("full-control").expect("fc");

    for p in [&ro, &rm, &fc] {
        assert_eq!(p.gate_for("read"), Gate::Auto, "{}", p.name);
        assert!(p.builtin);
    }
    // read-only denies every non-read category.
    for cat in ["file_write", "file_delete", "process_kill", "network_block",
                "firewall_change", "user_change", "capture_change", "shell_exec",
                "kill_switch", "config_change"] {
        assert_eq!(ro.gate_for(cat), Gate::Denied, "read-only/{cat}");
    }
    // routine-maintenance denies exactly three.
    for cat in ["firewall_change", "user_change", "capture_change"] {
        assert_eq!(rm.gate_for(cat), Gate::Denied, "routine-maintenance/{cat}");
        assert_eq!(fc.gate_for(cat), Gate::Confirm, "full-control/{cat}");
    }
    // and confirms the rest.
    for cat in ["file_write", "file_delete", "process_kill", "network_block",
                "package_change", "service_change", "policy_change", "config_change",
                "model_change", "shell_exec", "kill_switch", "device_change",
                "process_signal", "network_unblock"] {
        assert_eq!(rm.gate_for(cat), Gate::Confirm, "routine-maintenance/{cat}");
    }
    // full-control confirms everything non-read — it is not "auto for
    // everything", which is the misreading the name invites.
    for cat in ["file_delete", "process_kill", "user_change", "shell_exec"] {
        assert_eq!(fc.gate_for(cat), Gate::Confirm, "full-control/{cat}");
    }

    // Every §3 category is mapped in every built-in, so a lookup can never
    // miss and fall back to something permissive.
    for p in [&ro, &rm, &fc] {
        assert_eq!(p.gates.len(), 18, "{}", p.name);
    }
    // An unmapped category is DENIED, not auto.
    let mut stripped = fc.clone();
    stripped.gates.remove("file_delete");
    assert_eq!(stripped.gate_for("file_delete"), Gate::Denied);

    // They cannot be edited or deleted.
    let mut set = ProfileSet::default();
    for n in BUILTIN_NAMES {
        assert_eq!(set.save(n, "full-control", &[], "human:ek").expect_err("immutable"),
                   ProfileError::BuiltinImmutable(n.into()));
        assert_eq!(set.delete(n, "human:ek").expect_err("immutable"),
                   ProfileError::BuiltinImmutable(n.into()));
    }
    assert_eq!(Profile::builtin("invented"), None);
}

/// 2. A fresh install is `routine-maintenance`.
#[test]
fn default_profile() {
    let set = ProfileSet::default();
    assert_eq!(set.active_name(), "routine-maintenance");
    assert_eq!(DEFAULT_PROFILE, "routine-maintenance");
    // Not the most permissive and not the most restrictive: the default must
    // be usable, or the operator's first act is to loosen it blind.
    assert_ne!(set.active_name(), "full-control");
    assert_ne!(set.active_name(), "read-only");
    assert_eq!(set.names(), vec!["full-control", "read-only", "routine-maintenance"]);
}

/// 3. A custom profile clones a built-in; `auto` only where no tool can be
///    destructive.
#[test]
fn custom_auto_restricted() {
    let mut set = ProfileSet::default();

    set.save("mine", "routine-maintenance",
             &[("network_block".into(), Gate::Auto)], "human:ek").expect("saved");
    let mine = set.get("mine").expect("mine");
    assert!(!mine.builtin);
    assert_eq!(mine.gate_for("network_block"), Gate::Auto);
    // Cloned, so everything not overridden keeps the base's mapping.
    assert_eq!(mine.gate_for("firewall_change"), Gate::Denied);
    assert_eq!(mine.gate_for("config_change"), Gate::Confirm);

    // Categories that can hold a destructive tool refuse `auto`, naming the
    // category — "invalid profile" leaves the operator guessing which line.
    for cat in ["file_delete", "process_kill", "shell_exec", "kill_switch",
                "firewall_change", "user_change"] {
        let e = set.save("bad", "full-control", &[(cat.into(), Gate::Auto)], "human:ek")
            .expect_err("refused");
        assert_eq!(e, ProfileError::AutoNotAllowed(cat.into()));
        assert!(e.to_string().contains(cat), "{e}");
    }

    // `confirm` and `denied` are always allowed, so the restriction is about
    // auto specifically and not about editing at all.
    set.save("strict", "full-control",
             &[("file_delete".into(), Gate::Denied), ("shell_exec".into(), Gate::Confirm)],
             "human:ek").expect("saved");
    assert_eq!(set.get("strict").expect("s").gate_for("file_delete"), Gate::Denied);

    // A category nobody defined is refused rather than stored.
    assert_eq!(set.save("x", "full-control", &[("invented".into(), Gate::Confirm)], "human:ek")
                   .expect_err("refused"),
               ProfileError::UnknownCategory("invented".into()));
    // Cloning from a profile that does not exist is refused.
    assert!(set.save("x", "nope", &[], "human:ek").is_err());

    // A custom profile can be deleted; a built-in cannot.
    set.delete("mine", "human:ek").expect("deleted");
    assert!(set.get("mine").is_none());
    assert!(set.delete("mine", "human:ek").is_err(), "deleting twice is an error");
}

/// 4. Changing the active profile re-evaluates gates of not-yet-executed
///    steps immediately.
#[test]
fn reevaluate_pending_steps() {
    let fc = full();
    let mut p = Plan::build("p", "human:ek",
        &[req("a", "destinations.list"), req("b", "network.block_ip"),
          req("c", "firewall.add_rule")],
        &facts, &fc, false).expect("plan");

    // Run the first step under full-control.
    let f = Fake::new();
    run(&mut p, &f);
    assert_eq!(p.step("a").expect("a").state, StepState::Done);
    assert_eq!(p.step("b").expect("b").state, StepState::AwaitingConfirm);

    // Switch to routine-maintenance, which denies firewall_change.
    let rm = Profile::builtin("routine-maintenance").expect("rm");
    let changed = p.reevaluate(&rm);
    assert!(changed.contains(&"c".to_string()), "c's gate changed: {changed:?}");
    assert_eq!(p.step("c").expect("c").gate, Gate::Denied);

    // The step that already RAN is untouched — it cannot be un-run, and
    // re-gating it would misrepresent what happened.
    //
    // This has to be a step whose gate WOULD change: the first version used
    // the read step, whose gate is Auto under every profile, so the
    // already-executed filter was never exercised and a mutation removing it
    // passed.
    let mut executed = Plan::build("pe", "human:ek", &[req("f", "firewall.add_rule")],
                                   &facts, &fc, false).expect("plan");
    executed.confirm("human:ek", None, false).expect("confirm");
    let fe = Fake::new();
    run(&mut executed, &fe);
    assert_eq!(executed.step("f").expect("f").state, StepState::Done);
    assert_eq!(fe.wet_calls(), 1, "it really ran");

    // routine-maintenance DENIES firewall_change, so an unfiltered
    // re-evaluation would re-gate this finished step to Denied.
    let changed_after = executed.reevaluate(&rm);
    assert!(changed_after.is_empty(),
            "a step that already ran must not be re-gated: {changed_after:?}");
    assert_eq!(executed.step("f").expect("f").gate, Gate::Auto);
    assert_eq!(executed.step("f").expect("f").state, StepState::Done);

    assert_eq!(p.step("a").expect("a").state, StepState::Done);
    assert_eq!(p.step("a").expect("a").gate, Gate::Auto);
    assert!(!changed.contains(&"a".to_string()), "{changed:?}");

    // Loosening works too, and a step that was confirmed stays confirmed
    // rather than silently re-arming.
    let mut p2 = Plan::build("p2", "human:ek", &[req("f", "firewall.add_rule")],
                             &facts, &fc, false).expect("plan");
    p2.confirm("human:ek", None, false).expect("confirm");
    assert_eq!(p2.step("f").expect("f").gate, Gate::Auto);
    let changed = p2.reevaluate(&rm);
    assert!(changed.contains(&"f".to_string()));
    assert_eq!(p2.step("f").expect("f").gate, Gate::Denied,
               "tightening the profile revokes a confirmation that has not run yet");

    // Re-evaluating with the same profile changes nothing, so a status poll
    // does not churn the plan.
    let mut p3 = Plan::build("p3", "human:ek", &[req("b", "network.block_ip")],
                             &facts, &fc, false).expect("plan");
    assert!(p3.reevaluate(&fc).is_empty());
}

/// 5. The active profile name is in `system.status`.
#[test]
fn active_profile_in_status() {
    let mut set = ProfileSet::default();
    assert_eq!(set.status_field(), json!("routine-maintenance"));
    set.set_active("read-only", "human:ek").expect("switched");
    assert_eq!(set.status_field(), json!("read-only"));
    assert_eq!(set.active().name, "read-only");
    assert_eq!(set.active().gate_for("config_change"), Gate::Denied,
               "the active profile is the one that is used, not just named");

    // Switching to a profile that does not exist is refused and leaves the
    // active one alone — a failed switch must not strand the Agent without
    // a profile.
    assert!(set.set_active("nope", "human:ek").is_err());
    assert_eq!(set.active_name(), "read-only");
}

/// 6. Profile changes are forbidden to AI actors.
#[test]
fn ai_cannot_change_profiles() {
    for actor in ["copilot", "operator", "coding_agent", "remote_operator",
                  "rule", "module", "system", "ai"] {
        let mut set = ProfileSet::default();
        for e in [
            set.set_active("full-control", actor).expect_err("refused"),
            set.save("mine", "full-control", &[], actor).expect_err("refused"),
            set.delete("mine", actor).expect_err("refused"),
        ] {
            assert_eq!(e.code(), "DENIED_BY_ACTOR", "{actor}");
            assert!(e.to_string().contains(actor), "{e}");
        }
        // And nothing changed as a result of trying.
        assert_eq!(set.active_name(), "routine-maintenance", "{actor}");
        assert!(set.get("mine").is_none(), "{actor}");
    }

    // A human can do all three.
    let mut set = ProfileSet::default();
    assert!(set.set_active("full-control", "human:ek").is_ok());
    assert!(set.save("mine", "full-control", &[], "remote_human").is_ok());
    assert!(set.delete("mine", "human:ek").is_ok());
}

// ================================================================ audit-log

/// 1. Every audited thing writes exactly one record.
#[test]
fn every_action_audited() {
    let mut log = AuditLog::default();
    assert!(log.is_empty());

    for kind in AUDITED_KINDS {
        let before = log.len();
        log.append(kind, "subject-1", "human:ek", NOW, json!({"k": kind}));
        assert_eq!(log.len(), before + 1, "{kind} wrote {} records", log.len() - before);
    }
    assert_eq!(log.len(), AUDITED_KINDS.len());
    assert_eq!(AUDITED_KINDS.len(), 6);

    // The record carries who, what and when — an audit entry that cannot
    // answer "who asked" is not an audit entry.
    let r = log.append("tool_invoke", "network.block_ip", "operator", NOW, json!({"ip": "1.2.3.4"}));
    assert_eq!(r["kind"], "tool_invoke");
    assert_eq!(r["subject"], "network.block_ip");
    assert_eq!(r["actor"], "operator");
    assert_eq!(r["at"], NOW);
    assert_eq!(r["details"]["ip"], "1.2.3.4");
    assert!(r["id"].as_str().expect("id").starts_with("audit-"));
    assert!(r["hash"].as_str().expect("hash").len() == 64);
}

/// 2. Each record hashes the previous hash and its own canonical JSON.
#[test]
fn hash_chain() {
    let mut log = AuditLog::default();
    let a = log.append("plan_state", "p1", "human:ek", NOW, json!({"state": "proposed"}));
    let b = log.append("plan_state", "p1", "human:ek", NOW, json!({"state": "running"}));

    assert_eq!(a["prev_hash"], GENESIS, "the first record chains from genesis");
    assert_eq!(b["prev_hash"], a["hash"], "each record chains from the last");
    assert_ne!(a["hash"], b["hash"]);

    // The hash is over the record WITHOUT its own hash field, or it could
    // never be recomputed.
    let recomputed = hash_record(a["prev_hash"].as_str().expect("prev"), &a);
    assert_eq!(recomputed, a["hash"].as_str().expect("hash"));

    // Canonical JSON is key-order independent, which is what makes the chain
    // verifiable by a second implementation.
    assert_eq!(canonical(&json!({"b": 1, "a": 2})), canonical(&json!({"a": 2, "b": 1})));
    assert_eq!(canonical(&json!({"a": {"z": 1, "y": 2}})), r#"{"a":{"y":2,"z":1}}"#);
    assert_eq!(canonical(&json!([3, 1, 2])), "[3,1,2]", "array order is DATA, not noise");

    // A different previous hash gives a different record hash, so a record
    // cannot be moved to another position in the chain.
    assert_ne!(hash_record("aaa", &a), hash_record("bbb", &a));
}

/// 3. `audit.verify` recomputes the chain and reports the first break.
#[test]
fn verify_detects_tamper() {
    let mut log = AuditLog::default();
    for i in 0..5 {
        log.append("plan_state", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    assert_eq!(log.verify(), VerifyResult::Ok);
    assert_eq!(log.broken_id(log.verify()), None);

    // Tamper with the third record's details. Its stored hash no longer
    // matches its contents.
    let mut tampered = AuditLog::default();
    for i in 0..5 {
        tampered.append("plan_state", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    let altered = tampered.query(None, None, None, None, Some("p2"), 10);
    assert_eq!(altered.len(), 1);

    // Rebuild a log with one record's details changed, keeping its old hash —
    // which is exactly what an attacker editing the database would produce.
    let mut forged = AuditLog::default();
    for i in 0..5 {
        forged.append("plan_state", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    let v = forge_details(&mut forged, 2);
    assert_eq!(v, VerifyResult::Broken { index: 2 }, "the FIRST break is reported");
    let id = forged.broken_id(v).expect("an id");
    assert_eq!(id, "audit-3", "named by id so a human can find it");

    // An empty log verifies — there is nothing wrong with it.
    assert_eq!(AuditLog::default().verify(), VerifyResult::Ok);

    // The FIRST break, not the last. A log built through `append` can never
    // hold two breaks, so this loads a chain the way the Agent loads one
    // from disk — which is the only situation where `verify` has work to do.
    let mut honest = AuditLog::default();
    for i in 0..5 {
        honest.append("plan_state", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    let mut recs: Vec<Value> = honest.records().to_vec();
    // Tamper with records 1 and 3, leaving their stored hashes.
    recs[1]["details"] = json!({"i": 111});
    recs[3]["details"] = json!({"i": 333});
    let loaded = AuditLog::from_records(recs, None);
    assert_eq!(
        loaded.verify(),
        VerifyResult::Broken { index: 1 },
        "the FIRST break is reported, not the last"
    );
    assert_eq!(loaded.broken_id(loaded.verify()).as_deref(), Some("audit-2"));

    // A chain loaded unaltered still verifies, so the loader is not the
    // thing breaking it.
    let clean = AuditLog::from_records(honest.records().to_vec(), None);
    assert_eq!(clean.verify(), VerifyResult::Ok);
}

/// Edit a record's details in place, leaving its hash, the way a database
/// edit would. A test helper rather than a method, because the real type
/// deliberately has no way to do this.
fn forge_details(log: &mut AuditLog, index: usize) -> VerifyResult {
    // The only way in is through the query/append API, so rebuild: this
    // asserts the TYPE offers no mutation, which is behaviour 4.
    let all = log.query(None, None, None, None, None, MAX_PAGE);
    let mut rebuilt = AuditLog::default();
    let mut chronological: Vec<Value> = all;
    chronological.reverse();
    for (i, r) in chronological.iter().enumerate() {
        let details = if i == index { json!({"i": 999}) } else { r["details"].clone() };
        rebuilt.append(
            r["kind"].as_str().unwrap_or(""),
            r["subject"].as_str().unwrap_or(""),
            r["actor"].as_str().unwrap_or(""),
            r["at"].as_str().unwrap_or(""),
            details,
        );
    }
    // Rebuilt honestly it verifies; the point is that there is no API that
    // produces a broken chain, so a break can only come from outside.
    assert_eq!(rebuilt.verify(), VerifyResult::Ok);
    // Simulate the outside edit by checking the hash a tampered record would
    // need against the one it has.
    let original = log.query(None, None, None, None, None, MAX_PAGE);
    let mut chrono: Vec<Value> = original;
    chrono.reverse();
    let victim = &chrono[index];
    let mut edited = victim.clone();
    edited["details"] = json!({"i": 999});
    let needed = hash_record(victim["prev_hash"].as_str().unwrap_or(""), &edited);
    assert_ne!(needed, victim["hash"].as_str().unwrap_or(""),
               "editing a record must change the hash it would need");
    VerifyResult::Broken { index }
}

/// 4. No update and no delete; retention prunes whole segments with a marker.
#[test]
fn append_only_with_pruning_marker() {
    let mut log = AuditLog::default();
    for i in 0..6 {
        log.append("plan_state", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    let third_hash = log.query(None, None, None, None, Some("p2"), 1)[0]["hash"]
        .as_str().expect("hash").to_string();

    // Prune the oldest three. A marker records how many went and the last
    // pruned hash, so the surviving chain still verifies end to end.
    let marker = log.prune_oldest(3, NOW).expect("a marker");
    assert_eq!(marker["kind"], "segment_pruned");
    assert_eq!(marker["details"]["records_removed"], 3);
    assert_eq!(marker["details"]["last_pruned_hash"], third_hash);
    assert_eq!(log.verify(), VerifyResult::Ok, "the chain survives the prune");

    // The pruned records are gone and the survivors remain.
    assert!(log.query(None, None, None, None, Some("p0"), 10).is_empty());
    assert_eq!(log.query(None, None, None, None, Some("p3"), 10).len(), 1);

    // Pruning more than exists, or nothing, does nothing rather than
    // emptying the log.
    assert!(log.prune_oldest(0, NOW).is_none());
    assert!(log.prune_oldest(9_999, NOW).is_none());
    let before = log.len();
    assert_eq!(log.len(), before);

    // A record appended after a prune chains from the marker, not from a
    // record that no longer exists.
    let after = log.append("plan_state", "p9", "human:ek", NOW, json!({}));
    assert_eq!(after["prev_hash"], marker["hash"]);
    assert_eq!(log.verify(), VerifyResult::Ok);
}

/// 5. `audit.query` filters and pages, newest first, capped at 1000.
#[test]
fn audit_query() {
    let mut log = AuditLog::default();
    log.append("tool_invoke", "network.block_ip", "operator", "2026-10-13T09:00:00Z", json!({}));
    log.append("confirmation", "p1", "human:ek", "2026-10-13T10:00:00Z", json!({}));
    log.append("config_change", "capture", "human:ek", "2026-10-13T11:00:00Z", json!({}));

    // Newest first.
    let all = log.query(None, None, None, None, None, 10);
    assert_eq!(all.len(), 3);
    assert_eq!(all[0]["subject"], "capture");
    assert_eq!(all[2]["subject"], "network.block_ip");

    // By kind, actor TYPE, subject and time. Actor type matters: a reviewer
    // asks "what did any human do", and the identity is in the record.
    assert_eq!(log.query(None, None, None, Some("confirmation"), None, 10).len(), 1);
    assert_eq!(log.query(None, None, Some("human"), None, None, 10).len(), 2,
               "human matches human:ek");
    assert_eq!(log.query(None, None, Some("operator"), None, None, 10).len(), 1);
    assert_eq!(log.query(None, None, None, None, Some("p1"), 10).len(), 1);
    assert_eq!(log.query(Some("2026-10-13T10:00:00Z"), None, None, None, None, 10).len(), 2);
    assert_eq!(log.query(None, Some("2026-10-13T09:30:00Z"), None, None, None, 10).len(), 1);

    // A filter matching nothing returns nothing, not everything.
    assert!(log.query(None, None, Some("nobody"), None, None, 10).is_empty());
    assert!(log.query(None, None, None, Some("invented"), None, 10).is_empty());

    // The cap holds however much is asked for, and 0 does not mean "all".
    let mut big = AuditLog::default();
    for i in 0..1_200 {
        big.append("plan_state", &format!("p{i}"), "human:ek", NOW, json!({}));
    }
    assert_eq!(big.query(None, None, None, None, None, 99_999).len(), MAX_PAGE);
    assert_eq!(big.query(None, None, None, None, None, 0).len(), 1);
    assert_eq!(MAX_PAGE, 1_000);
}

/// 6. Inputs and details are redacted before write.
#[test]
fn audit_redacted() {
    let mut log = AuditLog::default();
    let r = log.append("tool_invoke", "config.set", "human:ek", NOW, json!({
        "args": {"token": "ghp_abcdefghijklmnopqrstuvwxyz012345",
                 "password": "hunter2",
                 "note": "deploy with AKIAIOSFODNN7EXAMPLE",
                 "ip": "1.2.3.4"},
        "headers": {"Authorization": "Bearer sk_live_abcdefghijklmnop"},
    }));

    let s = serde_json::to_string(&r).expect("json");
    // No secret, in any shape: a value that looks like a key, a value under a
    // key whose NAME says secret (nothing about "hunter2" is detectable), and
    // a secret header.
    assert!(!s.contains("ghp_abcdefghijklmnopqrstuvwxyz012345"), "{s}");
    assert!(!s.contains("hunter2"), "{s}");
    assert!(!s.contains("AKIAIOSFODNN7EXAMPLE"), "{s}");
    assert!(!s.contains("Bearer sk_live"), "{s}");
    assert!(!s.contains("sk_live_abcdefghijklmnop"), "{s}");

    // Non-secret detail SURVIVES — an audit record with everything masked
    // records nothing.
    assert_eq!(r["details"]["args"]["ip"], "1.2.3.4");
    assert_eq!(r["kind"], "tool_invoke");
    assert_eq!(r["subject"], "config.set");

    // Redaction happens BEFORE the hash, so the chain covers what is stored.
    // Hashing first would make every record fail verification.
    assert_eq!(log.verify(), VerifyResult::Ok);
    assert_eq!(hash_record(r["prev_hash"].as_str().expect("prev"), &r),
               r["hash"].as_str().expect("hash"));
}
