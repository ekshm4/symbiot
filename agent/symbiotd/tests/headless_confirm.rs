//! `03-agent/13-cli-and-packaging/headless-confirmations` — 5 tests, plus
//! `commands/generic_tools`.
//!
//! Confirming from a terminal is the path a server operator actually uses, so
//! it has to be as careful as the App's dialog. Two rules carry the weight:
//! the default answer is No, and there is no flag that confirms destructive
//! steps in bulk.

use serde_json::json;
use std::time::Duration;
use symbiotd::plan::*;
use symbiotd::plancli::*;
use symbiotd::profiles::Profile;

fn facts(name: &str) -> Option<ToolFacts> {
    let (cat, eff, rev) = match name {
        "destinations.list" => ("read", Effect::Read, true),
        "config.set" => ("config_change", Effect::Write, true),
        "network.block_ip" => ("network_block", Effect::Write, true),
        "network.unblock_ip" => ("network_unblock", Effect::Write, true),
        // A tool `describe` deliberately has no case for, so the
        // "name it rather than invent a description" claim is testable.
        "compliance.scan" => ("read", Effect::Read, true),
        "file.delete" => ("file_delete", Effect::Destructive, true),
        "process.kill" => ("process_kill", Effect::Destructive, false),
        _ => return None,
    };
    Some(ToolFacts {
        describe: symbiotd::plan::describe_generic,
        name: name.to_string(),
        category: cat.into(),
        effect: eff,
        reversible: rev,
        timeout: Duration::from_millis(5_000),
        supports_dry_run: true,
        input_schema: json!({"type": "object",
            "properties": {"ip": {"type": "string"}, "path": {"type": "string"},
                           "pid": {"type": "integer", "minimum": 1}},
            "required": [], "additionalProperties": false}),
    })
}

fn full() -> Profile {
    Profile::builtin("full-control").expect("built-in")
}

fn step(id: &str, tool: &str, args: serde_json::Value) -> StepRequest {
    StepRequest { id: id.into(), tool: tool.into(), args, declared_effect: None }
}

fn mixed_plan(id: &str, requester: &str) -> Plan {
    Plan::build(
        id,
        requester,
        &[
            step("s1", "network.block_ip", json!({"ip": "203.0.113.9"})),
            step("s2", "file.delete", json!({"path": "/tmp/bad"})),
            step("s3", "config.set", json!({})),
        ],
        &facts,
        &full(),
        false,
    )
    .expect("plan")
}

/// 1. `symbiot plans` lists open plans with title, requester including the
///    model for AI, and the next step awaiting confirmation.
#[test]
fn plans_list() {
    let mut a = mixed_plan("p1", "human:ek");
    a.steps[0].state = StepState::AwaitingConfirm;
    let mut b = mixed_plan("p2", "operator");
    b.model = Some("gpt-4o".into());
    b.steps[0].state = StepState::AwaitingConfirm;
    let mut done = mixed_plan("p3", "human:ek");
    done.state = PlanState::Done;

    let lines = plans_lines(&[a, b, done], 120);
    assert_eq!(lines.len(), 2, "only OPEN plans: {lines:?}");
    assert!(lines[0].contains("p1"), "{lines:?}");
    assert!(lines[1].contains("p2"), "{lines:?}");
    assert!(!lines.join("\n").contains("p3"), "a finished plan is not waiting");

    // The next step awaiting confirmation, so the operator knows what the
    // command will ask about.
    assert!(lines[0].contains("step s1"), "{}", lines[0]);
    assert!(lines[0].contains("network.block_ip"), "{}", lines[0]);

    // The MODEL for an AI plan: "the operator proposed this" is not enough
    // to judge a plan by.
    assert!(lines[1].contains("operator"), "{}", lines[1]);
    assert!(lines[1].contains("gpt-4o"), "the model is named: {}", lines[1]);
    assert!(!lines[0].contains("via"), "a human plan has no model: {}", lines[0]);

    // A plan with nothing awaiting says so rather than showing a blank.
    let quiet = mixed_plan("p4", "human:ek");
    let l = plans_lines(&[quiet], 120);
    assert!(l[0].contains("nothing waiting"), "{l:?}");

    // Nothing open is said in words, not as an empty list.
    assert_eq!(plans_lines(&[], 120), vec!["No plans are waiting."]);

    // A narrow terminal truncates and says it did.
    let mut n = mixed_plan("p5", "operator");
    n.model = Some("a-very-long-model-name-indeed".into());
    n.steps[0].state = StepState::AwaitingConfirm;
    let narrow = plans_lines(&[n], 40);
    assert!(narrow[0].chars().count() <= 40, "{}", narrow[0]);
    assert!(narrow[0].ends_with('…'), "{}", narrow[0]);
}

/// 2. The prompt shows description, command, destructive flag and undo
///    availability, and asks with No as the default.
#[test]
fn interactive_confirm() {
    let p = mixed_plan("p1", "human:ek");

    let lines = step_prompt(&p, "s2").expect("a prompt");
    let joined = lines.join("\n");

    // A plain description AND the exact command: one to decide by, one to
    // check.
    assert!(joined.contains("delete /tmp/bad"), "{joined}");
    assert!(joined.contains("file.delete"), "{joined}");
    assert!(joined.contains("path=/tmp/bad"), "{joined}");

    // Destructive and undo are both stated, and in the alarming direction
    // they are shouted — a confirm prompt that renders "destructive: no" and
    // "destructive: yes" identically is no warning at all.
    assert!(joined.contains("destructive: YES"), "{joined}");
    assert!(joined.contains("can undo:    yes"), "{joined}");

    // The question names the step number and spells out the default. `[y/N]`
    // with the capital on N is the convention that says which way Enter
    // goes, and Enter must mean No.
    assert!(joined.contains("Confirm step 2? [y/N]"), "{joined}");
    assert!(!joined.contains("[Y/n]"), "the default must be No: {joined}");

    // A non-destructive, non-reversible step reads differently in both
    // fields, so neither is a constant.
    let irreversible = step_prompt(&p, "s1").expect("s1").join("\n");
    assert!(irreversible.contains("destructive: no"), "{irreversible}");
    let mut k = Plan::build("p", "human:ek", &[step("k", "process.kill", json!({"pid": 42}))],
                            &facts, &full(), false).expect("plan");
    k.steps[0].state = StepState::AwaitingConfirm;
    let kp = step_prompt(&k, "k").expect("k").join("\n");
    assert!(kp.contains("can undo:    NO"), "{kp}");
    assert!(kp.contains("stop process 42"), "{kp}");

    // The step number is 1-based and counts the whole plan, so "step 2 of 3"
    // tells the operator where they are.
    assert!(joined.contains("Step 2 of 3"), "{joined}");

    // An unknown tool is NAMED rather than described: inventing a
    // description for a tool this code does not know would be worse than
    // showing the name. The first version of this only checked an unknown
    // STEP ID, so the describe fallback was never exercised and a mutation
    // replacing it with a reassuring phrase passed.
    let unknown = Plan::build("pu", "human:ek",
                              &[step("u", "compliance.scan", json!({}))],
                              &facts, &full(), false).expect("plan");
    let up = step_prompt(&unknown, "u").expect("u").join("\n");
    assert!(up.contains("run compliance.scan"), "the tool is named: {up}");
    assert!(!up.to_lowercase().contains("safe"), "nothing is invented about it: {up}");

    // And an unknown step id has no prompt at all.
    assert!(step_prompt(&p, "nope").is_none());

    // The command line is shown for a step with no args too.
    let c = step_prompt(&p, "s3").expect("s3").join("\n");
    assert!(c.contains("config.set"), "{c}");
}

/// 3. Non-interactive needs `--step` per step; `--all-non-destructive` is
///    limited; there is NO flag that confirms destructive steps in bulk.
#[test]
fn scripted_confirm_limits() {
    // One step at a time.
    assert_eq!(parse_confirm_args(&["--step", "s1"], false).expect("ok"),
               ConfirmArgs::Step("s1".into()));
    // The bulk flag that IS allowed.
    assert_eq!(parse_confirm_args(&["--all-non-destructive"], false).expect("ok"),
               ConfirmArgs::AllNonDestructive);
    // A terminal needs no flag.
    assert_eq!(parse_confirm_args(&[], true).expect("ok"), ConfirmArgs::Interactive);

    // No prompt is possible without a terminal, so silently confirming would
    // be exactly the bulk confirmation this forbids.
    assert_eq!(parse_confirm_args(&[], false).expect_err("refused"),
               CliError::NeedsStepOrFlag);
    assert_eq!(parse_confirm_args(&["--step"], false).expect_err("no id"),
               CliError::NeedsStepOrFlag);
    // `--step` must not swallow the NEXT FLAG as a step id: confirming a
    // step nobody named is the failure.
    assert_eq!(
        parse_confirm_args(&["--step", "--step"], false).expect_err("a flag is not an id"),
        CliError::NeedsStepOrFlag
    );
    assert_eq!(
        parse_confirm_args(&["--step", "--quiet"], false).expect_err("a flag is not an id"),
        CliError::NeedsStepOrFlag
    );

    // `--step X --all-non-destructive` is contradictory and REFUSED. The
    // first version of this code silently preferred the bulk flag, which
    // confirms more than --step alone would — the ambiguity resolved in the
    // unsafe direction.
    assert_eq!(
        parse_confirm_args(&["--step", "s1", "--all-non-destructive"], false)
            .expect_err("contradictory"),
        CliError::NeedsStepOrFlag
    );
    assert_eq!(
        parse_confirm_args(&["--all-non-destructive", "--step", "s1"], false)
            .expect_err("contradictory in either order"),
        CliError::NeedsStepOrFlag
    );
    // A real id still works, including one with a dash inside it.
    assert_eq!(parse_confirm_args(&["--step", "s-1"], false).expect("ok"),
               ConfirmArgs::Step("s-1".into()));

    // Every flag that smells like "confirm everything" is refused BY NAME, so
    // an operator who reaches for one is told why rather than left to
    // discover it does not exist.
    for flag in ["--all", "--yes", "-y", "--force", "--all-steps", "--confirm-all",
                 "--non-interactive"] {
        let e = parse_confirm_args(&[flag], false).expect_err(flag);
        assert_eq!(e, CliError::NoBulkDestructive(flag.to_string()));
        let msg = e.to_string();
        assert!(msg.contains(flag), "{msg}");
        assert!(msg.contains("--step"), "it points at what to use instead: {msg}");
        assert!(msg.contains("prevent"), "and says why: {msg}");
    }
    // Even combined with the allowed one.
    assert!(parse_confirm_args(&["--all-non-destructive", "--yes"], false).is_err());

    // And the limit is real against a plan, not just in the parser:
    // --all-non-destructive leaves the destructive step waiting.
    let mut p = mixed_plan("p1", "human:ek");
    let confirmed = apply_confirm(&mut p, &ConfirmArgs::AllNonDestructive).expect("bulk");
    assert!(confirmed.contains(&"s1".to_string()), "{confirmed:?}");
    assert!(confirmed.contains(&"s3".to_string()), "{confirmed:?}");
    assert!(!confirmed.contains(&"s2".to_string()), "the destructive step: {confirmed:?}");

    // Which then needs its own --step.
    let one = apply_confirm(&mut p, &ConfirmArgs::Step("s2".into())).expect("step");
    assert_eq!(one, vec!["s2"]);
}

/// 4. Confirmation is sent with actor `human` and channel `cli`, and the CLI
///    cannot be used from an AI sandbox because it has no socket.
#[test]
fn human_channel() {
    assert_eq!(ACTOR, "human");
    assert_eq!(CHANNEL, "cli");

    let e = confirm_envelope("p1", Some("s2"), false);
    assert_eq!(e["actor"], "human");
    assert_eq!(e["channel"], "cli");
    assert_eq!(e["plan"], "p1");
    assert_eq!(e["step"], "s2");
    assert_eq!(e["all_remaining_non_destructive"], false);

    // The actor is not a parameter: there is no way to send a CLI
    // confirmation as anything else, which is the point.
    let bulk = confirm_envelope("p1", None, true);
    assert_eq!(bulk["actor"], "human");
    assert_eq!(bulk["all_remaining_non_destructive"], true);
    assert!(bulk["step"].is_null());

    // Without the socket it fails at the connection, which is a stronger
    // guarantee than detecting a sandbox: it does not depend on anyone
    // remembering to check.
    assert!(connect_check(true).is_ok());
    let e = connect_check(false).expect_err("no socket");
    assert_eq!(e, CliError::NoSocket);
    assert_eq!(e.code(), "NOT_AUTHENTICATED");
    // And the message is the plain fix, not a code.
    let msg = e.to_string();
    assert!(msg.contains("symbiotd running"), "{msg}");
    assert!(msg.contains("systemctl start symbiotd"), "{msg}");
    assert_ne!(e.exit_code(), 0);

    // An AI actor cannot confirm even if it somehow reached the socket,
    // because the plan layer refuses it — the CLI is not the only guard.
    let mut p = mixed_plan("p1", "human:ek");
    assert_eq!(p.confirm("operator", Some("s1"), false).expect_err("refused").code(),
               "DENIED_BY_ACTOR");
}

/// 5. `symbiot cancel <plan>` and `symbiot undo <plan> <step>` exist.
#[test]
fn cancel_and_undo() {
    let mut plans = vec![mixed_plan("p1", "human:ek"), mixed_plan("p2", "human:ek")];

    let msg = cancel(&mut plans, "p1").expect("cancelled");
    assert!(msg.contains("p1") && msg.contains("cancelled"), "{msg}");
    assert_eq!(plans[0].state, PlanState::Cancelled);
    // Nothing is left pending, so a cancelled plan cannot resume.
    for s in &plans[0].steps {
        assert_ne!(s.state, StepState::Pending, "{}", s.id);
        assert_ne!(s.state, StepState::AwaitingConfirm, "{}", s.id);
    }
    // And only that plan.
    assert_eq!(plans[1].state, PlanState::Proposed);

    // Cancelling a plan that does not exist is an error, not a silent
    // success.
    let e = cancel(&mut plans, "nope").expect_err("unknown");
    assert_eq!(e, CliError::NoSuchPlan("nope".into()));
    assert_eq!(e.code(), "NOT_FOUND");
    assert_eq!(e.exit_code(), 4);

    // Undo goes through the plan layer, so it is gated like any plan — the
    // CLI adds no shortcut.
    let mut done = mixed_plan("p3", "human:ek");
    done.confirm("human", Some("s1"), false).expect("confirm");
    let mut invoke = |s: &Step, _dry: bool| ToolOutcome {
        ok: true,
        result: json!({"did": s.tool}),
        undo: Some(json!({"tool": "network.unblock_ip", "args": {"ip": "203.0.113.9"}})),
        error: None,
        took: Duration::from_millis(1),
    };
    advance(&mut done, &mut Run { invoke: &mut invoke });
    assert_eq!(done.step("s1").expect("s1").state, StepState::Done);

    let u = undo_plan(&done, "s1", "human:ek", &facts, &full(), "p3-undo")
        .expect("an undo plan");
    assert_eq!(u.steps.len(), 1);
    assert_eq!(u.undoes_step.as_deref(), Some("s1"));
    // Gated, not auto: an undo changes the machine too.
    assert_ne!(u.steps[0].gate, symbiotd::profiles::Gate::Auto);

    // Undoing a step that never ran has no stored undo and says so.
    assert!(undo_plan(&done, "s3", "human:ek", &facts, &full(), "x").is_err());
}

/// `commands/generic_tools`: `symbiot tools list` and `tools call` expose
/// every tool, and a write tool creates a plan instead of executing.
#[test]
fn generic_tools() {
    // A read tool goes straight through.
    let read = Plan::build("p", "human:ek", &[step("r", "destinations.list", json!({}))],
                           &facts, &full(), false).expect("plan");
    assert_eq!(read.steps[0].gate, symbiotd::profiles::Gate::Auto,
               "a read needs no plan ceremony");

    // A WRITE tool called generically becomes a plan that waits, rather than
    // running. That is the whole claim: `tools call` must not be a way round
    // the confirm step.
    let write = Plan::build("p", "human:ek", &[step("w", "config.set", json!({}))],
                            &facts, &full(), false).expect("plan");
    assert_eq!(write.steps[0].gate, symbiotd::profiles::Gate::Confirm);
    assert_eq!(write.state, PlanState::Proposed);

    // And a destructive one, under every built-in profile.
    for name in symbiotd::profiles::BUILTIN_NAMES {
        let p = Profile::builtin(name).expect("built-in");
        let built = Plan::build("p", "human:ek", &[step("d", "file.delete", json!({}))],
                                &facts, &p, false);
        match built {
            Ok(plan) => assert_ne!(plan.steps[0].gate, symbiotd::profiles::Gate::Auto,
                                   "{name} would run a destructive tool call outright"),
            // read-only denies it, which is stricter still.
            Err(e) => assert_eq!(e.code(), "DENIED_BY_PROFILE", "{name}"),
        }
    }

    // A tool nobody serves is refused by name rather than attempted.
    let e = Plan::build("p", "human:ek", &[step("x", "invented.tool", json!({}))],
                        &facts, &full(), false).expect_err("unknown");
    assert_eq!(e.code(), "NOT_FOUND");

    // Args are validated before anything is planned, so a typo is caught at
  // the call rather than at execution.
    let bad = Plan::build("p", "human:ek",
                          &[step("x", "process.kill", json!({"pid": 0}))],
                          &facts, &full(), false).expect_err("bad args");
    assert_eq!(bad.code(), "INVALID_ARGS");
}
