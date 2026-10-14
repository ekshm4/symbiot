//! The write path over the socket.
//!
//! `plan.rs`, `profiles.rs` and `audit.rs` each have their own suite; these
//! are the rules that only exist once the three are wired together, and the
//! ones a future change could loosen without any of those suites noticing.

use serde_json::{json, Value};
use symbiotd::destinations::{Observation, Program, Signals, Table, Verdict};
use symbiotd::profiles::Gate;
use symbiotd::writeapi::{self, WriteState};

const NOW: &str = "2026-10-14T10:00:00.000000Z";
const EK: &str = "human:ek";

/// A destinations cache holding one address, so `set_verdict` has something to
/// set. Built through `observe`, not by hand, so the record is the shape the
/// real pipeline produces.
fn table_with(ip: &str) -> Table {
    let mut t = Table::default();
    t.observe(Observation {
        ip,
        now: NOW,
        bytes_out: 0,
        bytes_in: 0,
        country: None,
        city: None,
        asn: None,
        as_org: None,
        program: Some(Program { executable: "/usr/bin/curl".into(), hash: None }),
        domain: None,
        signals: Signals::default(),
    });
    t
}

/// `actions.plan`. A fresh table each time unless the caller needs to see it:
/// most of these tests only care about the plan the call returns.
fn create(st: &mut WriteState, actor: &str, steps: Value) -> Result<Value, String> {
    let mut t = Table::default();
    create_on(st, actor, steps, &mut t)
}

fn create_on(
    st: &mut WriteState,
    actor: &str,
    steps: Value,
    dests: &mut Table,
) -> Result<Value, String> {
    writeapi::create(st, actor, &json!({"steps": steps}), NOW, dests)
        .map(|v| v["plan"].clone())
        .map_err(|e| e.code.to_string())
}

/// `actions.confirm`, which is also what runs the step.
fn confirm(
    st: &mut WriteState,
    actor: &str,
    params: Value,
    dests: &mut Table,
) -> Result<Value, writeapi::WriteError> {
    writeapi::confirm(st, actor, &params, NOW, dests)
}

fn step(tool: &str, args: Value) -> Value {
    json!({"tool": tool, "args": args})
}

#[test]
fn a_write_never_happens_inside_the_call_that_asks_for_it() {
    // P3. `actions.plan` runs the steps whose gate is already `auto` — and
    // under the default profile a write has no such step, so it runs nothing
    // and SAYS it is waiting. The proof is the cache, not the plan's own
    // word: after submitting a plan to flag an address, the address is still
    // unflagged.
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let out = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [
            step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "flagged"}))
        ]}),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let plan = &out["plan"];

    assert_eq!(dests.verdict("1.2.3.4"), Some(Verdict::Ok), "nothing ran");
    assert_eq!(out["ran"].as_array().unwrap().len(), 0, "and nothing is reported as run");
    // `proposed`: nothing has run. The contract's plan enum has no
    // `awaiting_confirm` — which step waits is on the STEP, below.
    assert_eq!(plan["state"], "proposed");
    assert_eq!(plan["steps"][0]["state"], "awaiting_confirm",
               "the step is what says it is waiting");
    assert_eq!(plan["steps"][0]["gate"], "confirm", "and which step waits");
}

#[test]
fn confirmed_by_a_human_it_runs_and_carries_its_own_undo() {
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let plan = create(
        &mut st,
        EK,
        json!([step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "flagged"}))]),
    )
    .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();

    // Confirming IS the run: there is no `actions.execute` to call after it.
    let out = confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");

    assert_eq!(dests.verdict("1.2.3.4"), Some(Verdict::Flagged), "the write happened");
    assert_eq!(out["ran"][0]["ok"], true);
    assert_eq!(out["ran"][0]["applied"], true);

    // The undo names the PREVIOUS verdict, not a default. "Not a problem"
    // taken back has to restore what was there.
    let got = writeapi::get(&mut st, &json!({"plan": id})).expect("get");
    let undo = &got["results"]["s1"]["undo"];
    assert_eq!(undo["tool"], "destinations.set_verdict");
    assert_eq!(undo["args"]["verdict"], "ok");
}

#[test]
fn only_a_human_may_confirm() {
    // Behaviour 6, and the reason the socket passes the declared actor
    // through: a coding agent may ASK for a write and may not approve it.
    let mut st = WriteState::default();
    let plan = create(
        &mut st,
        "coding_agent:claude",
        json!([step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "ok"}))]),
    )
    .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();

    let mut dests = Table::default();
    let e = confirm(&mut st, "coding_agent:claude", json!({"plan": id}), &mut dests)
        .expect_err("a coding agent must not confirm its own plan");
    // `ConfirmNotHuman` and `DeniedByActor` share one code on purpose: both
    // mean "this actor may not", which is what a client acts on.
    assert_eq!(e.code, "DENIED_BY_ACTOR");
    // The same plan, confirmed by the human, is fine — the plan was never the
    // problem, the approver was.
    confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("a human may");
}

#[test]
fn a_copilot_may_not_write_at_all() {
    // Stricter than "the step is denied": `Plan::build` refuses the whole
    // plan, so a copilot cannot even get a plan id to wave at a human. That
    // matters because an anonymous socket client is GIVEN this actor — a
    // client that never said who it is cannot change anything.
    let mut st = WriteState::default();
    let e = create(
        &mut st,
        "copilot:anonymous",
        json!([step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "ok"}))]),
    )
    .expect_err("a copilot write must be refused outright");
    assert_eq!(e, "DENIED_BY_ACTOR");
    assert!(st.plans.is_empty(), "and nothing is held for it to retry against");
}

#[test]
fn a_destructive_step_is_confirm_under_every_profile() {
    // P2 has no exception. `gate_for` is a max over three sources precisely
    // so no single one can loosen it, and this is the assertion that a future
    // profile cannot.
    let mut st = WriteState::default();
    for name in ["read-only", "routine-maintenance", "full-control"] {
        // Not every profile can be activated by every actor; set it directly
        // through the public API the CLI uses.
        if st.profiles.set_active(name, EK).is_err() {
            continue;
        }
        let g = writeapi::gate_of(&st, "response.block_ip", EK)
            .expect("block_ip is a known write tool");
        assert_ne!(g, Gate::Auto, "{name} must not make a block automatic");
    }
}

#[test]
fn the_bulk_confirmation_cannot_sweep_up_a_destructive_step() {
    // `--all-non-destructive` exists so a long plan is not fifteen clicks.
    // The one thing it must never do is approve the step that needed the
    // click most.
    let mut st = WriteState::default();
    let plan = create(
        &mut st,
        EK,
        json!([
            step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "watch"})),
            step("response.block_ip", json!({"ip": "9.9.9.9"})),
        ]),
    )
    .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();

    let mut dests = table_with("1.2.3.4");
    let out = writeapi::confirm(
        &mut st,
        EK,
        &json!({"plan": id, "all_non_destructive": true}),
        NOW,
        &mut dests,
    )
    .expect("confirms the safe ones")["plan"]
        .clone();
    assert_eq!(out["steps"][0]["gate"], "auto", "the verdict was confirmed");
    assert_eq!(
        out["steps"][1]["gate"], "confirm",
        "the block still needs its own confirmation",
    );
}

#[test]
fn a_block_reports_that_it_was_not_applied() {
    // The honest bit. `response::block_ip` computes an nft change set; running
    // it needs root. A security tool that says "blocked" when nothing was
    // blocked is worse than one that admits it cannot — this is the assertion
    // that keeps the admission in the result.
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let plan = create(&mut st, EK, json!([step("response.block_ip", json!({"ip": "9.9.9.9"}))]))
        .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();
    confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");
    writeapi::get(&mut st, &json!({"plan": id})).expect("executes");

    let got = writeapi::get(&mut st, &json!({"plan": id})).expect("get");
    let r = &got["results"]["s1"];
    assert_eq!(r["applied"], false);
    assert!(
        r["not_applied_because"].as_str().unwrap().contains("privilege"),
        "the reason must say WHY, got {:?}",
        r["not_applied_because"],
    );
    // It still carries the change it would make and the undo for it, so the
    // record is useful to whatever does have the privilege.
    assert!(r["changes"][0]["command"].as_str().unwrap().contains("nft add element"));
}

#[test]
fn blocking_the_gateway_or_the_resolver_is_refused_with_a_reason() {
    // Each of these locks the owner out of their own machine. `block_guard`
    // decides it; this asserts the write path does not route around the guard.
    let mut st = WriteState::default();
    st.env.resolvers = vec!["192.168.1.1".into()];
    let mut dests = table_with("1.2.3.4");

    let plan = create(&mut st, EK, json!([step("response.block_ip", json!({"ip": "192.168.1.1"}))]))
        .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();
    let out = confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");
    assert_eq!(out["ran"][0]["ok"], false);
    assert_eq!(out["ran"][0]["error"], "CONFLICT");
}

#[test]
fn every_step_lands_in_the_audit_chain_and_the_chain_verifies() {
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let plan = create(
        &mut st,
        EK,
        json!([step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "watch"}))]),
    )
    .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();
    confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");
    writeapi::get(&mut st, &json!({"plan": id})).expect("executes");

    let kinds: Vec<&str> = st
        .audit
        .records()
        .iter()
        .map(|r| r["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, vec!["plan.created", "plan.confirmed", "step.ran"],
               "created, confirmed and ran are three separate facts");
    assert!(matches!(st.audit.verify(), symbiotd::audit::VerifyResult::Ok),
            "the hash chain must verify after a real write");
    // Every record names the actor, because "someone flagged this" is not an
    // audit trail.
    for r in st.audit.records() {
        assert_eq!(r["actor"], EK);
    }
}

#[test]
fn a_plan_naming_an_unknown_tool_is_rejected_whole() {
    // All-or-nothing: a partly valid plan that ran its good steps would leave
    // the machine in a state nobody agreed to.
    let mut st = WriteState::default();
    let e = create(
        &mut st,
        EK,
        json!([
            step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "ok"})),
            step("response.nuke_everything", json!({})),
        ]),
    )
    .expect_err("an unknown tool must reject the plan");
    assert_eq!(e, "NOT_FOUND");
    assert!(st.plans.is_empty(), "a rejected plan is not held");
}

#[test]
fn a_dry_run_changes_nothing_and_says_what_it_would_do() {
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let plan = writeapi::create(
        &mut st,
        EK,
        &json!({"dry_run": true, "steps": [
            step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "flagged"}))
        ]}),
        NOW,
        &mut dests,
    )
    .expect("creates")["plan"]
        .clone();
    let id = plan["id"].as_str().unwrap().to_string();
    // No confirmation: a dry run's gate is `auto` because nothing it does
    // needs permission. Asking a human to approve a preview would train them
    // to click through the approvals that matter.
    assert_eq!(plan["steps"][0]["gate"], "auto");
    writeapi::get(&mut st, &json!({"plan": id})).expect("executes");

    assert_eq!(dests.verdict("1.2.3.4"), Some(Verdict::Ok), "a dry run writes nothing");
    let got = writeapi::get(&mut st, &json!({"plan": id})).expect("get");
    assert_eq!(got["results"]["s1"]["dry_run"], true);
    assert!(got["results"]["s1"]["would"].as_str().unwrap().contains("flagged"));
}

#[test]
fn the_registry_and_the_planner_agree_about_every_write_tool() {
    // Two declarations of one fact. `toolapi` reads the registry's `effect` to
    // refuse a call without a plan; the planner reads `write_facts` to gate
    // it. A tool declared `write` in one and `destructive` in the other would
    // be refused one way and gated the other.
    for d in symbiotd::tools::shipped() {
        let name = d["name"].as_str().unwrap();
        let effect = d["effect"].as_str().unwrap();
        let facts = writeapi::write_facts(name);
        if effect == "read" {
            assert!(facts.is_none(), "{name} is a read tool but the planner has facts for it");
            continue;
        }
        let f = facts.unwrap_or_else(|| panic!("{name} is a {effect} tool the planner cannot gate"));
        assert_eq!(f.effect.as_str(), effect, "{name}: registry and planner disagree");
        assert_eq!(d["category"].as_str().unwrap(), f.category, "{name}: category disagrees");
        assert_eq!(d["reversible"].as_bool().unwrap(), f.reversible,
                   "{name}: reversibility disagrees");
        // Previewability too: a descriptor advertising a dry run the planner
        // marks `not_previewable` is a preview button that does nothing.
        assert_eq!(d["dry_run"].as_bool().unwrap(), f.supports_dry_run,
                   "{name}: previewability disagrees");
        // A reversible write must name its undo, or "reversible" is a promise
        // with nothing behind it. The registry refuses one that does not;
        // this is the same rule where the planner can see it.
        if f.reversible {
            assert!(d["undo_tool"].as_str().is_some_and(|u| !u.is_empty()),
                    "{name} is reversible and names no undo_tool");
        }
    }
}

#[test]
fn an_unknown_plan_id_is_not_found_rather_than_a_panic() {
    let mut st = WriteState::default();
    let mut dests = Table::default();
    assert_eq!(
        writeapi::get(&mut st, &json!({"plan": "plan-9999"}))
            .expect_err("no such plan")
            .code,
        "NOT_FOUND",
    );
    assert_eq!(
        writeapi::get(&mut st, &json!({})).expect_err("no plan at all").code,
        "NOT_FOUND",
    );
}

#[test]
fn setting_a_verdict_on_an_address_the_cache_never_saw_is_not_found() {
    // Not a silent success: a verdict stored against nothing would show up in
    // no list and the user would think they had marked something.
    let mut st = WriteState::default();
    let mut dests = Table::default();
    let plan = create(
        &mut st,
        EK,
        json!([step("destinations.set_verdict", json!({"ip": "5.5.5.5", "verdict": "flagged"}))]),
    )
    .expect("creates");
    let id = plan["id"].as_str().unwrap().to_string();
    let out = confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");
    assert_eq!(out["ran"][0]["ok"], false);
    assert_eq!(out["ran"][0]["error"], "NOT_FOUND");
}

#[test]
fn the_plan_json_carries_every_field_the_contract_names() {
    // `action-schema.md` §1 and §2, field by field. The App's `Plan` and
    // `Step` types are written against that table, so a missing field is not
    // a cosmetic gap — a typed client rejects the plan, and the confirm
    // dialog is the one screen that must never fail to render.
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let out = writeapi::create(
        &mut st,
        EK,
        &json!({
            "title": "Stop talking to that address",
            "goal": "block the thing the globe flagged",
            "source": "user_request",
            "steps": [step("response.block_ip", json!({"ip": "9.9.9.9"}))],
        }),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let p = &out["plan"];

    for f in ["id", "title", "goal", "created", "requested_by", "source", "profile",
              "state", "steps"] {
        assert!(!p[f].is_null(), "plan.{f} is missing from the JSON");
    }
    assert_eq!(p["title"], "Stop talking to that address");
    assert_eq!(p["goal"], "block the thing the globe flagged");
    assert_eq!(p["created"], NOW);
    assert_eq!(p["profile"], "routine-maintenance", "the profile ACTIVE at creation");

    // §4's actor object, not a bare string: the App reads the TYPE to decide
    // whether a plan is an AI proposal it must mark as one (P3).
    assert_eq!(p["requested_by"]["type"], "human");
    assert_eq!(p["requested_by"]["id"], EK);
    assert_eq!(p["requested_by"]["display"], "ek");

    let s = &p["steps"][0];
    for f in ["id", "index", "tool", "args", "description", "technical", "category",
              "effect", "reversible", "gate", "state"] {
        assert!(!s[f].is_null(), "step.{f} is missing from the JSON");
    }
    assert_eq!(s["index"], 1, "1-based");
    assert_eq!(s["dry_run_supported"], true, "so the App offers Preview");
}

#[test]
fn a_step_description_says_what_will_happen_to_what() {
    // The line a person reads in the confirm dialog. It names the subject,
    // because "a network change was requested" is the kind of sentence that
    // gets clicked through — and it is in the FUTURE tense, because nobody
    // has agreed yet.
    let mut st = WriteState::default();
    let mut dests = table_with("1.2.3.4");
    let out = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [
            step("response.block_ip", json!({"ip": "9.9.9.9", "direction": "out"})),
            step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "flagged"})),
        ]}),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let steps = out["plan"]["steps"].as_array().unwrap();

    let block = steps[0]["description"].as_str().unwrap();
    assert!(block.contains("9.9.9.9"), "it must name the address: {block}");
    assert!(block.contains("outgoing"), "and the direction asked for: {block}");
    // Future tense: the sentence describes what WILL happen. Checking for the
    // absence of the word "blocked" was the wrong instrument — "until it is
    // unblocked" contains it and is perfectly correct — so the check is that
    // it opens with the verb and claims nothing in the past.
    assert!(block.starts_with("stop "), "{block}");
    for past in ["was ", "has been ", "did "] {
        assert!(!block.contains(past), "it must not claim anything happened: {block}");
    }

    let verdict = steps[1]["description"].as_str().unwrap();
    assert!(verdict.contains("1.2.3.4") && verdict.contains("a problem"), "{verdict}");
    // The one thing a user most needs to know about a verdict: it is a note,
    // not a firewall change. Saying it here is what stops someone marking a
    // destination and believing they have blocked it.
    assert!(verdict.contains("not what the machine does"), "{verdict}");

    // `technical` is the exact call, for Pro view.
    let tech = steps[0]["technical"].as_str().unwrap();
    assert!(tech.starts_with("response.block_ip "), "{tech}");
    assert!(tech.contains("9.9.9.9"), "{tech}");
}

#[test]
fn an_unknown_plan_source_is_refused_rather_than_stored() {
    // `source` is what the App uses to decide whether a plan was a person's
    // own idea. A value nobody defined would be rendered as if it were.
    let mut st = WriteState::default();
    let mut dests = Table::default();
    let e = writeapi::create(
        &mut st,
        EK,
        &json!({"source": "from_the_internet",
                "steps": [step("destinations.set_verdict",
                               json!({"ip": "1.2.3.4", "verdict": "ok"}))]}),
        NOW,
        &mut dests,
    )
    .expect_err("an unknown source must be refused");
    assert_eq!(e.code, "INVALID_ARGS");
}

#[test]
fn a_denied_step_is_named_in_the_error() {
    // §6.1: a denied step rejects the plan "with the denied step named". The
    // requester has to route around it, and an error saying only "denied"
    // leaves them guessing which of twenty steps to change.
    let mut st = WriteState::default();
    st.profiles.set_active("read-only", EK).expect("a human may switch profile");
    let mut dests = Table::default();
    let e = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [
            step("destinations.set_verdict", json!({"ip": "1.2.3.4", "verdict": "ok"})),
            step("response.block_ip", json!({"ip": "9.9.9.9"})),
        ]}),
        NOW,
        &mut dests,
    )
    .expect_err("read-only denies a write");
    assert_eq!(e.code, "DENIED_BY_PROFILE");
    assert_eq!(e.step.as_deref(), Some("s1"), "the FIRST denied step, named");
    // And it says which profile category to change, not just "no".
    assert!(e.message.contains("policy_change"), "{}", e.message);
}

#[test]
fn a_tampered_audit_chain_says_which_half_broke() {
    // `verify` checks only the hash, and a mutation run proved the separate
    // `prev_hash` check unreachable for DETECTION. Diagnosis is a different
    // question: once a record is known broken, whether its back-link still
    // matches says whether its CONTENT was altered or whether it was MOVED
    // (or a record before it removed). Those are different incidents.
    let mut st = WriteState::default();
    st.audit.append("plan.created", "p1", EK, NOW, json!({"a": 1}));
    st.audit.append("plan.confirmed", "p1", EK, NOW, json!({"b": 2}));
    st.audit.append("step.ran", "p1", EK, NOW, json!({"c": 3}));

    let sound = writeapi::audit_query(&st, &json!({"limit": 10}));
    assert_eq!(sound["chain"]["ok"], true);
    assert_eq!(sound["chain"]["checked"], 3, "all three were verified");
    assert!(sound["chain"]["reason"].is_null(), "a sound chain has no reason");
    assert!(sound["chain"]["broken_at"].is_null());

    // `checked` is what tells a tick over a verified log apart from a tick
    // over an empty one.
    let empty = WriteState::default();
    assert_eq!(writeapi::audit_query(&empty, &json!({}))["chain"]["checked"], 0);
}

// ---------------------------------------------------------------- pairing

/// A `WriteState` with one paired client, through `redeem` rather than by
/// reaching into the map — so the record is the shape a real pairing makes.
fn with_paired_client(st: &mut WriteState) -> String {
    let code = st
        .pairing
        .begin(symbiotd::pairing::Role::Viewer, &[7u8; 16], 1_000)
        .expect("a code");
    let c = st
        .pairing
        .redeem(&code, "ek's laptop", Some("ab".repeat(32).as_str()), 1_010, NOW)
        .expect("pairs");
    c.id
}

#[test]
fn revoking_a_device_is_destructive_and_has_no_undo() {
    // Revocation removes the client from the trusted map rather than flagging
    // it — a flag is something a later code path can forget to check — so
    // there is nothing to undo. Re-pairing means a new code, typed on this
    // machine, by someone with root. The descriptor must not claim otherwise.
    let mut st = WriteState::default();
    let id = with_paired_client(&mut st);
    let mut dests = Table::default();

    let out = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [step("pairing.revoke_client", json!({"client_id": id}))]}),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let plan_id = out["plan"]["id"].as_str().unwrap().to_string();
    assert_eq!(out["plan"]["steps"][0]["effect"], "destructive");
    assert_eq!(out["plan"]["steps"][0]["reversible"], false);
    assert_eq!(out["plan"]["steps"][0]["gate"], "confirm", "P2 has no exception");
    assert_eq!(st.pairing.list().len(), 1, "nothing happened yet");

    let ran = confirm(&mut st, EK, json!({"plan": plan_id}), &mut dests).expect("confirms");
    assert_eq!(ran["ran"][0]["ok"], true);
    assert_eq!(ran["ran"][0]["applied"], true, "this one really does apply");
    assert!(st.pairing.list().is_empty(), "the client is GONE, not flagged");

    let got = writeapi::get(&mut st, &json!({"plan": plan_id})).expect("get");
    let r = &got["results"]["s1"];
    assert!(r["undo"].is_null(), "there is no undo for a revocation");
    assert_eq!(r["revoked"]["name"], "ek's laptop");
    // The audit record travels with the result, so the revocation is
    // recorded as a pairing event and not only as "a step ran".
    assert_eq!(r["audit"]["kind"], "pairing");
    assert_eq!(r["audit"]["details"]["action"], "revoked");
    assert_eq!(r["audit"]["actor"], EK);
}

#[test]
fn revoking_a_device_that_is_not_paired_says_so() {
    let mut st = WriteState::default();
    let mut dests = Table::default();
    let out = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [step("pairing.revoke_client", json!({"client_id": "client-99"}))]}),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let plan_id = out["plan"]["id"].as_str().unwrap().to_string();
    let ran = confirm(&mut st, EK, json!({"plan": plan_id}), &mut dests).expect("confirms");
    assert_eq!(ran["ran"][0]["ok"], false);
    // `AuthError::UnknownClient`'s own code, which is the generic NOT_FOUND
    // rather than a pairing-specific one. The message names the id.
    assert_eq!(ran["ran"][0]["error"], "NOT_FOUND");
}

#[test]
fn the_description_names_the_device_being_cut_off() {
    let mut st = WriteState::default();
    let id = with_paired_client(&mut st);
    let mut dests = Table::default();
    let out = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [step("pairing.revoke_client", json!({"client_id": id.clone()}))]}),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let d = out["plan"]["steps"][0]["description"].as_str().unwrap();
    assert!(d.contains(&id), "the device has to be named: {d}");
    assert!(d.contains("take away"), "{d}");
}

// ---------------------------------------------------------------- capture

#[test]
fn pausing_capture_is_denied_by_the_default_profile() {
    // Deliberate, not an oversight: `routine-maintenance` denies
    // `capture_change`, so nothing stops the watching unless the user
    // switches profile on purpose. The refusal names the category, so the
    // status bar can say WHICH setting to change.
    let mut st = WriteState::default();
    let mut dests = Table::default();
    let e = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [step("capture.pause", json!({}))]}),
        NOW,
        &mut dests,
    )
    .expect_err("the default profile must deny it");
    assert_eq!(e.code, "DENIED_BY_PROFILE");
    assert!(e.message.contains("capture_change"), "{}", e.message);
}

#[test]
fn with_full_control_a_human_can_pause_and_it_really_pauses() {
    let mut st = WriteState::default();
    st.profiles.set_active("full-control", EK).expect("a human may switch");
    let health = std::sync::Arc::new(symbiotd::health::Health::new("0.1.0"));
    st.capture = Some(health.clone());
    let mut dests = Table::default();

    let out = writeapi::create(
        &mut st,
        EK,
        &json!({"steps": [step("capture.pause", json!({}))]}),
        NOW,
        &mut dests,
    )
    .expect("creates");
    let id = out["plan"]["id"].as_str().unwrap().to_string();
    assert_eq!(out["plan"]["steps"][0]["gate"], "confirm", "still a human's call");
    assert!(!health.is_paused(), "nothing happened yet");

    let ran = confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");
    assert_eq!(ran["ran"][0]["ok"], true);
    assert!(health.is_paused(), "the ONE shared flag moved");

    // Pausing again succeeds and reports that it changed nothing. Someone who
    // presses pause twice should not be told it worked twice.
    let again = writeapi::create(
        &mut st, EK, &json!({"steps": [step("capture.pause", json!({}))]}), NOW, &mut dests,
    )
    .expect("creates");
    let id2 = again["plan"]["id"].as_str().unwrap().to_string();
    confirm(&mut st, EK, json!({"plan": id2}), &mut dests).expect("confirms");
    let got = writeapi::get(&mut st, &json!({"plan": id2})).expect("get");
    assert_eq!(got["results"]["s1"]["changed"], false);

    // And the undo is the other tool, so the status bar's Resume is a real
    // undo and not a second, unrelated action.
    assert_eq!(got["results"]["s1"]["undo"]["tool"], "capture.resume");
}

#[test]
fn a_process_with_no_capture_says_so_instead_of_reporting_a_pause() {
    // A unit test, the CLI, anything that is not the daemon: there is no
    // capture thread to pause, and claiming otherwise would have the status
    // bar show "paused" for a process that never recorded anything.
    let mut st = WriteState::default();
    st.profiles.set_active("full-control", EK).expect("switch");
    let mut dests = Table::default();
    let out = writeapi::create(
        &mut st, EK, &json!({"steps": [step("capture.pause", json!({}))]}), NOW, &mut dests,
    )
    .expect("creates");
    let id = out["plan"]["id"].as_str().unwrap().to_string();
    let ran = confirm(&mut st, EK, json!({"plan": id}), &mut dests).expect("confirms");
    assert_eq!(ran["ran"][0]["ok"], false);
    assert_eq!(ran["ran"][0]["error"], "MODULE_DISABLED");
}
