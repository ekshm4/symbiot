//! `03-agent/13-cli-and-packaging/commands` behaviour 3 — `symbiot alerts`.

use serde_json::{json, Value};
use symbiotd::alertcmd::*;
use symbiotd::cliout::Style;

fn alert(id: &str, risk: &str, status: &str, ts: &str, what: &str) -> Value {
    json!({
        "schema": {"version": "1.0"},
        "alert": {"id": id, "created": ts, "updated": ts, "status": status,
                  "severity": 4, "risk_label": risk, "category": "anomaly",
                  "confidence": "high"},
        "detector": {"type": "rule", "id": "unusual_destination", "version": "1"},
        "summary": {"what": what,
                    "why": "This program has not talked to that country before.",
                    "todo": "Block it, or mark it expected."},
        "technical": {"title": "unusual_destination"},
        "risk": risk,
        "title": what,
        "rule": {"id": "unusual_destination"},
    })
}

fn fixtures() -> Vec<Value> {
    vec![
        alert("a-1", "ACT NOW", "open", "2026-10-13T09:00:00Z",
              "update-helper connected to a server in a new country"),
        alert("a-2", "WATCH", "acknowledged", "2026-10-13T10:00:00Z",
              "chrome opened an unusual number of connections"),
        alert("a-3", "WATCH", "resolved", "2026-10-13T08:00:00Z", "an old finding"),
        alert("a-4", "FYI", "false_positive", "2026-10-13T07:00:00Z", "a known backup job"),
    ]
}

#[test]
fn alerts_commands() {
    let a = fixtures();
    let style = Style::detect(false, None);

    // ------------------------------------------------------------- list
    // Open and acknowledged only by default: a list that includes everything
    // ever resolved is a list nobody reads.
    let lines = dispatch(&["list"], &a, style, 100).expect("list");
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].contains("a-2"), "newest first: {lines:?}");
    assert!(lines[1].contains("a-1"));
    assert!(!lines.join("\n").contains("a-3"), "resolved is hidden: {lines:?}");
    assert!(!lines.join("\n").contains("a-4"), "false positive is hidden: {lines:?}");

    // Each line carries the id, the risk, the state and the plain summary.
    assert!(lines[1].contains("ACT NOW"), "{}", lines[1]);
    assert!(lines[1].contains("open"), "{}", lines[1]);
    assert!(lines[1].contains("update-helper"), "{}", lines[1]);

    // --all shows the closed ones too.
    let all = dispatch(&["list", "--all"], &a, style, 100).expect("list all");
    assert_eq!(all.len(), 4, "{all:?}");

    // A narrow terminal truncates rather than wrapping, and says it did.
    let narrow = dispatch(&["list"], &a, style, 48).expect("list");
    for l in &narrow {
        assert!(l.chars().count() <= 48, "{} is {} chars", l, l.chars().count());
    }
    assert!(narrow.iter().any(|l| l.ends_with('…')), "{narrow:?}");

    // Nothing open is said in plain language, not as an empty list.
    let closed_only = vec![a[2].clone(), a[3].clone()];
    let empty = dispatch(&["list"], &closed_only, style, 100).expect("list");
    assert_eq!(empty, vec!["Nothing needs your attention."]);
    assert_eq!(
        dispatch(&["list", "--all"], &[], style, 100).expect("list"),
        vec!["No alerts."],
        "and an empty store says something different"
    );

    // `alerts` with no subcommand is `list`, which is what a user expects.
    assert_eq!(dispatch(&[], &a, style, 100).expect("default"), lines);

    // ------------------------------------------------------------- show
    // what / why / todo first, technical detail after.
    let shown = dispatch(&["show", "a-1"], &a, style, 100).expect("show");
    let joined = shown.join("\n");
    assert!(joined.contains("update-helper"), "{joined}");
    assert!(joined.contains("new country"), "{joined}");
    let what_at = joined.find("update-helper").expect("what");
    let tech_at = joined.find("unusual_destination").unwrap_or(usize::MAX);
    assert!(what_at < tech_at, "the plain layer must come first:\n{joined}");

    // ------------------------------------------- ack / resolve / false-positive
    let out = dispatch(&["ack", "a-1"], &a, style, 100).expect("ack");
    assert!(out[0].contains("a-1") && out[0].contains("acknowledged"), "{out:?}");
    let out = dispatch(&["resolve", "a-1"], &a, style, 100).expect("resolve");
    assert!(out[0].contains("resolved"), "{out:?}");
    // Both spellings of the CLI word work; the stored value has an underscore
    // and the typed word has a hyphen.
    for spelling in ["false-positive", "false_positive"] {
        let out = dispatch(&[spelling, "a-1"], &a, style, 100).expect(spelling);
        assert!(out[0].contains("false_positive"), "{out:?}");
    }

    // The transition is applied to the alert, with the actor and the previous
    // state recorded — "who closed this and when" is the question asked after
    // the fact, and the old state is part of the answer.
    let updated = apply(&a[0], Action::Ack, "human:cli", "2026-10-13T11:00:00Z").expect("ack");
    assert_eq!(updated["alert"]["status"], "acknowledged");
    let h = updated["alert"]["history"].as_array().expect("history");
    assert_eq!(h.len(), 1);
    assert_eq!(h[0]["actor"], "human:cli");
    assert_eq!(h[0]["from"], "open");
    assert_eq!(h[0]["to"], "acknowledged");
    assert_eq!(h[0]["at"], "2026-10-13T11:00:00Z");

    // History is APPENDED, never replaced.
    let twice = apply(&updated, Action::Resolve, "human:cli", "2026-10-13T12:00:00Z")
        .expect("resolve");
    assert_eq!(twice["alert"]["history"].as_array().expect("history").len(), 2);
    assert_eq!(twice["alert"]["status"], "resolved");

    // An acknowledged alert can be resolved, but acknowledging it twice is
    // refused rather than silently doing nothing.
    assert!(matches!(
        apply(&a[1], Action::Ack, "x", "now"),
        Err(CmdError::Refused { .. })
    ));
    assert!(apply(&a[1], Action::Resolve, "x", "now").is_ok());

    // `alert-schema.md` §2.4: a closed alert cannot be acked or resolved
    // again — something a user has dealt with coming back in the open list is
    // the one outcome that makes the list untrustworthy.
    for closed in [&a[2], &a[3]] {
        for action in [Action::Ack, Action::Resolve] {
            let r = apply(closed, action, "x", "now");
            assert!(
                matches!(r, Err(CmdError::Refused { .. })),
                "{:?} + {action:?} should be refused, got {r:?}",
                closed["alert"]["status"]
            );
        }
    }

    // But "any -> false_positive" IS allowed, and that is not an oversight: a
    // user who resolved something and then realised it was never real must
    // still be able to say so, because that is what writes the training
    // label.
    let fp = apply(&a[2], Action::FalsePositive, "human:cli", "now")
        .expect("a resolved alert can still be marked a false positive");
    assert_eq!(fp["alert"]["status"], "false_positive");
    assert!(may_transition(State::Resolved, State::FalsePositive).is_ok());
    assert!(may_transition(State::Suppressed, State::FalsePositive).is_ok());

    // Marking the same thing twice is still refused.
    assert!(apply(&a[3], Action::FalsePositive, "x", "now").is_err());

    assert!(may_transition(State::Resolved, State::Open).is_err());
    assert!(may_transition(State::Open, State::Resolved).is_ok());
    assert!(may_transition(State::Open, State::Acknowledged).is_ok());
    // Suppression comes from a rule, so the CLI has no action for it.
    assert!(may_transition(State::Open, State::Suppressed).is_err());

    // §2.5: a false positive writes the training label `normal` on the
    // primary event, but only when ML produced the alert — labelling a rule's
    // output would teach the model from data it never scored.
    let mut ml = a[0].clone();
    ml["detector"]["type"] = json!("ml");
    ml["evidence"] = json!({"primary": {"event": {"category": "network"}}});
    let fp = apply(&ml, Action::FalsePositive, "human:cli", "now").expect("fp");
    assert_eq!(fp["evidence"]["primary"]["symbiot"]["labels"]["training"], "normal");
    let rule_fp = apply(&a[0], Action::FalsePositive, "human:cli", "now").expect("fp");
    assert!(
        rule_fp["evidence"]["primary"]["symbiot"]["labels"].get("training").is_none(),
        "a rule's alert must not produce a training label"
    );

    // The refusal says WHY, in words a user can act on.
    let err = apply(&a[2], Action::Ack, "x", "now").expect_err("refused");
    let msg = err.to_string();
    assert!(msg.contains("already closed"), "{msg}");
    assert!(msg.contains("false positive"), "it should name what IS still allowed: {msg}");
    assert_eq!(err.code(), "INVALID_STATE");
    assert_ne!(err.exit_code(), 0, "behaviour 8: a failure exits non-zero");

    // ------------------------------------------------------------- errors
    let e = dispatch(&["show", "a-99"], &a, style, 100).expect_err("not found");
    assert_eq!(e, CmdError::NotFound("a-99".into()));
    assert_eq!(e.code(), "NOT_FOUND");
    assert!(e.to_string().contains("a-99"), "the message names the id: {e}");

    let e = dispatch(&["show"], &a, style, 100).expect_err("no id");
    assert_eq!(e.code(), "INVALID_ARGS");
    assert!(e.to_string().contains("id"), "{e}");

    let e = dispatch(&["delete", "a-1"], &a, style, 100).expect_err("unknown");
    assert_eq!(e.code(), "INVALID_ARGS");
    // The message lists what IS valid — a bare "unknown subcommand" makes the
    // user go and read the manual.
    let msg = e.to_string();
    for valid in ["list", "show", "ack", "resolve", "false-positive"] {
        assert!(msg.contains(valid), "{msg} should name {valid}");
    }

    // Every exit code is non-zero and they are not all the same, so a script
    // can tell "no such alert" from "wrong state".
    let a1 = CmdError::NotFound("x".into()).exit_code();
    let a2 = CmdError::Refused { from: State::Resolved, to: State::Open, why: "x".into() }
        .exit_code();
    let a3 = CmdError::MissingId("show").exit_code();
    for c in [a1, a2, a3] {
        assert_ne!(c, 0);
    }
    assert_ne!(a1, a2);
    assert_ne!(a2, a3);

    // Every state and action name round-trips, so a stored alert cannot be
    // read back as the wrong state.
    for s in [State::Open, State::Acknowledged, State::Resolved,
              State::FalsePositive, State::Suppressed] {
        assert_eq!(State::parse(s.as_str()), Some(s), "{s:?}");
    }
    assert_eq!(State::parse("deleted"), None, "an unknown state is not silently open");
    assert!(State::Open.is_open() && State::Acknowledged.is_open());
    assert!(!State::Resolved.is_open() && !State::FalsePositive.is_open());
    assert!(!State::Suppressed.is_open(), "a suppressed alert is not waiting on anyone");
    assert_eq!(Action::parse("nope"), None);
}
