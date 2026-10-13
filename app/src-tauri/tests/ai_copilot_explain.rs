//! `02-backend/02-ai-engine` — `copilot` (1) and `explain-this` (4).

use serde_json::{json, Value};
use symbiot_app_lib::ai::copilot::*;
use symbiot_app_lib::ai::explain::*;
use symbiot_app_lib::ai::router::Role;
use symbiot_app_lib::ai::runtime::{tools_for_role, SUGGESTION_TOOLS};

// ===================================================================== copilot

/// 6. Copilot never calls a write tool other than the §6 suggestion
///    allowlist.
#[test]
fn no_writes() {
    // The rule, directly.
    assert!(copilot_may_call("destinations.list", "read"));
    assert!(copilot_may_call("events.query", "read"));
    assert!(copilot_may_call("ml.suggest_labels", "write"), "the §6 allowlist");
    assert!(!copilot_may_call("response.block_ip", "write"));
    assert!(!copilot_may_call("file.delete", "destructive"));
    assert!(!copilot_may_call("rules.enable", "write"));
    assert!(!copilot_may_call("config.set", "write"));

    // And enforced where it matters: by not OFFERING the tool. A model never
    // shown a write tool cannot spend a turn asking for it.
    let all = vec![
        json!({"name": "destinations.list", "effect": "read"}),
        json!({"name": "ml.suggest_labels", "effect": "write"}),
        json!({"name": "rules.enable", "effect": "write"}),
        json!({"name": "file.delete", "effect": "destructive"}),
    ];
    let offered: Vec<&str> = tools_for_role(Role::Copilot, &all)
        .iter()
        .map(|t| t["name"].as_str().unwrap_or(""))
        .map(|s| Box::leak(s.to_string().into_boxed_str()) as &str)
        .collect();
    assert!(offered.contains(&"destinations.list"), "{offered:?}");
    assert!(offered.contains(&"ml.suggest_labels"), "{offered:?}");
    assert!(!offered.contains(&"rules.enable"), "{offered:?}");
    assert!(!offered.contains(&"file.delete"), "{offered:?}");

    // The allowlist is exactly §6's, so adding to it is a deliberate contract
    // change and not something that drifts in.
    assert_eq!(SUGGESTION_TOOLS, ["ml.suggest_labels"]);

    // Every draft is state "draft" — there is no constructor that makes
    // anything else, which is what keeps "Copilot drafts" structural rather
    // than a convention.
    struct Ok_;
    impl Validator for Ok_ {
        fn validate(&mut self, _t: &str, _b: &Value) -> Result<(), String> {
            Ok(())
        }
    }
    for kind in [DraftKind::Rule, DraftKind::Policy, DraftKind::Labels,
                 DraftKind::Command, DraftKind::Plan] {
        let d = draft(kind, |_| (json!({"x": 1}), "because".into()), &mut Ok_);
        assert_eq!(d.state, "draft", "{kind:?}");
        assert_eq!(d.kind, kind);
        assert!(!d.reason.is_empty(), "{kind:?} needs a reason the user can judge");
    }

    // Each kind is validated by the system that OWNS it, not by Copilot's own
    // opinion of whether the YAML it wrote is valid.
    assert_eq!(DraftKind::Rule.validator(), Some("rules.validate"));
    assert_eq!(DraftKind::Policy.validator(), Some("privacy.preview_policy"));
    assert_eq!(DraftKind::Labels.validator(), Some("ml.suggest_labels"));
    // A command and a plan have no validator: no tool can say whether a
    // command is the one the user wanted.
    assert_eq!(DraftKind::Command.validator(), None);
    assert_eq!(DraftKind::Plan.validator(), None);

    // Behaviour 1: an invalid draft is retried ONCE, then shown with the
    // error. A model that produced invalid YAML twice will usually produce it
    // a third time, and spending the user's tokens finding out is worse than
    // showing them the problem.
    struct Always(u32);
    impl Validator for Always {
        fn validate(&mut self, _t: &str, _b: &Value) -> Result<(), String> {
            self.0 += 1;
            Err("line 3: unknown field `wen`".into())
        }
    }
    let mut v = Always(0);
    let mut generated = 0;
    let d = draft(
        DraftKind::Rule,
        |n| {
            generated += 1;
            (json!({"attempt": n}), "a rule for the new destination".into())
        },
        &mut v,
    );
    assert_eq!(generated, 2, "generated once, then retried once");
    assert_eq!(v.0, 2, "and validated each time");
    assert_eq!(d.attempts, 2);
    assert!(!d.is_valid());
    assert_eq!(d.validation_error.as_deref(), Some("line 3: unknown field `wen`"),
               "the error is SHOWN, not swallowed");
    assert_eq!(d.validated_by.as_deref(), Some("rules.validate"));

    // A draft that validates on the retry is returned as valid.
    struct SecondTime(u32);
    impl Validator for SecondTime {
        fn validate(&mut self, _t: &str, _b: &Value) -> Result<(), String> {
            self.0 += 1;
            if self.0 == 1 { Err("bad".into()) } else { Ok(()) }
        }
    }
    let d = draft(DraftKind::Rule, |n| (json!({"n": n}), "r".into()), &mut SecondTime(0));
    assert!(d.is_valid(), "{d:?}");
    assert_eq!(d.attempts, 2);
    assert_eq!(d.body["n"], 2, "the SECOND body is the one returned");

    // One that validates first time is not retried.
    let d = draft(DraftKind::Rule, |n| (json!({"n": n}), "r".into()), &mut Ok_);
    assert_eq!(d.attempts, 1);
    assert!(d.is_valid());

    // Behaviour 4: a command draft carries the component and a plain reason.
    let c = command_draft("globe", "symbiot destinations list --verdict flagged",
                          "to see which destinations were flagged");
    assert_eq!(c.kind, DraftKind::Command);
    assert_eq!(c.state, "draft");
    assert_eq!(c.body["component"], "globe");
    assert!(c.body["command"].as_str().expect("cmd").starts_with("symbiot "));
    assert!(c.reason.contains("to see"), "{}", c.reason);

    for k in ["rule", "policy", "labels", "command", "plan"] {
        assert_eq!(DraftKind::parse(k).expect(k).as_str(), k);
    }
    assert_eq!(DraftKind::parse("execute"), None);
}

// ================================================================ explain-this

fn detector(kind: &str) -> Detector {
    Detector { kind: kind.into(), id: "unusual_destination".into(), version: "1.2".into() }
}

fn explanation(missing: Vec<String>) -> Explanation {
    Explanation {
        what: "update-helper connected to a server in Moldova.".into(),
        why: "This program has never talked to that country before.".into(),
        todo: "Block it if you do not recognise it, or mark it expected.".into(),
        detector: detector("rule"),
        missing_evidence: missing,
        evidence_used: vec!["events.query".into(), "destinations.get".into()],
    }
}

/// 1. A three-part answer, from evidence fetched with read tools.
#[test]
fn three_part_answer() {
    let e = explanation(vec![]);
    let lines = e.render();
    let joined = lines.join("\n");

    // All three parts, each labelled, in order. Kept as separate fields so
    // the UI cannot render two and drop the third.
    assert!(joined.contains("What happened:"), "{joined}");
    assert!(joined.contains("Why it matters:"), "{joined}");
    assert!(joined.contains("What to do:"), "{joined}");
    let w = joined.find("What happened:").expect("what");
    let y = joined.find("Why it matters:").expect("why");
    let t = joined.find("What to do:").expect("todo");
    assert!(w < y && y < t, "the three parts must be in order:\n{joined}");

    assert!(joined.contains("Moldova"), "{joined}");
    assert!(joined.contains("never talked to that country"), "{joined}");

    // The evidence it used is named, so an explanation can be traced to the
    // tools that produced it.
    assert!(e.evidence_used.contains(&"events.query".to_string()));
    for t in EVIDENCE_TOOLS {
        assert!(!t.is_empty());
    }
    assert_eq!(EVIDENCE_TOOLS.len(), 3);
    assert!(e.is_complete());
}

/// 2. The answer states which detector found it, and that the AI only
///    explains.
#[test]
fn detector_attribution() {
    for (kind, expect) in [
        ("rule", "a rule"),
        ("ml", "a model"),
        ("module", "module"),
    ] {
        let a = detector(kind).attribution();
        assert!(a.contains(expect), "{kind}: {a}");
        assert!(a.contains("unusual_destination"), "{kind}: it must name the detector: {a}");
        // The claim that matters: a user who thinks the AI found the problem
        // will trust the AI's judgement about it.
        assert!(a.contains("not by the AI"), "{kind}: {a}");
        assert!(a.contains("does not detect"), "{kind}: {a}");
    }
    // An ml detector names its VERSION, because a retrained model is a
    // different detector.
    assert!(detector("ml").attribution().contains("1.2"));

    // An unknown detector kind is still attributed rather than silently
    // becoming "the AI".
    let a = detector("heuristic").attribution();
    assert!(a.contains("heuristic"), "{a}");
    assert!(a.contains("not by the AI"), "{a}");

    // And it appears in the rendered answer, after the three parts.
    let e = explanation(vec![]);
    let joined = e.render().join("\n");
    assert!(joined.contains("not by the AI"), "{joined}");
    assert!(
        joined.find("What to do:").expect("todo") < joined.find("not by the AI").expect("attr"),
        "the attribution comes after the answer, not instead of it"
    );
}

/// 3. Missing evidence is stated, not guessed around.
#[test]
fn honest_gaps() {
    let target = json!({
        "alert": {"id": "a-1"},
        "evidence": {"event_ids": ["e-1", "e-2", "e-3"]},
    });

    // Everything present: nothing to report.
    let m = missing_evidence(&target, &["e-1".into(), "e-2".into(), "e-3".into()]);
    assert!(m.is_empty(), "{m:?}");
    let e = explanation(m);
    assert!(e.is_complete());
    assert!(!e.render().join("\n").contains("no longer stored"));

    // Retention has removed two: say which.
    let m = missing_evidence(&target, &["e-2".into()]);
    assert_eq!(m, vec!["e-1", "e-3"], "{m:?}");
    let e = explanation(m);
    assert!(!e.is_complete());
    let joined = e.render().join("\n");
    assert!(joined.contains("no longer stored"), "{joined}");
    assert!(joined.contains("e-1") && joined.contains("e-3"), "{joined}");
    assert!(joined.contains("based on what is left"),
            "it must say the explanation is partial: {joined}");

    // The three parts are STILL there — a gap makes the answer partial, not
    // absent.
    assert!(joined.contains("What happened:"), "{joined}");

    // A target with no evidence list at all is not a gap report full of
    // nothing.
    assert!(missing_evidence(&json!({}), &[]).is_empty());
    // And everything missing is reported, not just the first.
    let m = missing_evidence(&target, &[]);
    assert_eq!(m.len(), 3, "{m:?}");
}

/// 4. Explanations are cached per target for the session.
#[test]
fn session_cache() {
    let mut c = SessionCache::default();
    let d = detector("rule");

    assert!(c.get("a-1", &d).is_none(), "nothing cached yet");
    assert_eq!(c.misses(), 1);
    assert!(c.is_empty());

    c.put("a-1", explanation(vec![]));
    let hit = c.get("a-1", &d).expect("cached");
    assert!(hit.what.contains("Moldova"));
    assert_eq!(c.hits(), 1);
    assert_eq!(c.len(), 1);

    // A different target is a different entry — a cache keyed loosely would
    // explain one alert with another's answer.
    assert!(c.get("a-2", &d).is_none());

    // The detector VERSION is part of the key: a retrained model is a
    // different detector, and serving the old explanation for its finding
    // would attribute it to a version that never ran.
    let mut retrained = detector("ml");
    retrained.version = "1.3".into();
    let mut e = explanation(vec![]);
    e.detector = detector("ml");
    c.put("a-3", e);
    assert!(c.get("a-3", &detector("ml")).is_some(), "same version hits");
    assert!(c.get("a-3", &retrained).is_none(), "a new version must not hit");

    // Per SESSION: it is cleared rather than persisted, because an
    // explanation written against yesterday's evidence would otherwise be
    // served after retention had deleted the evidence it cites.
    c.clear();
    assert!(c.is_empty());
    assert!(c.get("a-1", &d).is_none());
}

/// 5. `draft('plan', …)` returns a Copilot plan draft that appears in Plan
///    View as a draft needing Adopt.
#[test]
fn plan_drafts() {
    use symbiot_app_lib::ai::guard::Locality;
    use symbiot_app_lib::ai::injection;
    use symbiot_app_lib::ai::runtime::intercept_call;

    struct NoValidator;
    impl Validator for NoValidator {
        fn validate(&mut self, _t: &str, _b: &Value) -> Result<(), String> {
            Ok(())
        }
    }

    // A plan draft is a Draft like any other Copilot output, so nothing about
    // it can take effect by existing.
    let d = draft(
        DraftKind::Plan,
        |_| (
            json!({"steps": [{"tool": "response.block_ip", "args": {"ip": "203.0.113.9"}}]}),
            "this address is new for update-helper".into(),
        ),
        &mut NoValidator,
    );
    assert_eq!(d.kind, DraftKind::Plan);
    assert_eq!(d.state, "draft");
    assert!(!d.reason.is_empty(), "the card needs a reason the user can judge");
    assert_eq!(d.body["steps"][0]["tool"], "response.block_ip");

    // There is no validator for a plan, because no tool can say whether a
    // plan is the one the user wanted — that is what Plan View is for.
    assert_eq!(DraftKind::Plan.validator(), None);
    assert!(d.validated_by.is_none());
    assert_eq!(d.attempts, 1, "no validator means no retry loop");

    // The runtime's side agrees: a write Copilot asks for becomes a DRAFT,
    // not a proposal, so Plan View shows Adopt rather than Confirm. The two
    // halves have to agree or the card would offer the wrong button.
    let allowed = intercept_call(
        Role::Copilot,
        "llama3",
        Locality::Local,
        &json!({"name": "ml.suggest_labels", "effect": "write"}),
        &json!({}),
        &[] as &[injection::DataBlock],
        "suggest labels for these events",
    )
    .expect("a suggestion tool is allowed");
    assert_eq!(allowed.state, "draft");
    assert_eq!(allowed.actor, "copilot");
    // And it still needs a human on every step.
    assert_eq!(allowed.steps[0]["confirm"], true);

    // An Operator's plan is "proposed" instead, which is the distinction
    // Plan View renders differently — asserted here so the two states cannot
    // drift into meaning the same thing.
    let proposed = intercept_call(
        Role::Operator,
        "llama3",
        Locality::Local,
        &json!({"name": "response.block_ip", "effect": "write"}),
        &json!({"ip": "203.0.113.9"}),
        &[] as &[injection::DataBlock],
        "block 203.0.113.9",
    )
    .expect("operator may propose");
    assert_eq!(proposed.state, "proposed");
    assert_ne!(proposed.state, allowed.state);

    // Copilot asking for a real write is refused outright rather than
    // becoming a draft, so "draft" never means "it nearly happened".
    assert!(intercept_call(
        Role::Copilot,
        "llama3",
        Locality::Local,
        &json!({"name": "response.block_ip", "effect": "write"}),
        &json!({"ip": "203.0.113.9"}),
        &[] as &[injection::DataBlock],
        "block it",
    )
    .is_err());

    // The model is recorded on the draft, because Plan View shows which
    // model proposed it and "Copilot suggested this" is not enough to judge
    // it by.
    assert_eq!(allowed.model, "llama3");
    assert_eq!(allowed.locality, Locality::Local);
}
