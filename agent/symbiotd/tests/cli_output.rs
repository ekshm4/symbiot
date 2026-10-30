//! `03-agent/13-cli-and-packaging/cli-output-design`, behaviours 1–8.
//!
//! On a headless machine the CLI is the whole interface, so what it prints is
//! a contract. These test the printer directly rather than shelling out: a
//! contract only checkable by running a binary and reading stdout does not get
//! checked, which is how the 15-line budget came to be asserted by
//! `[ "$lines" -le 15 ]` — a test that passed when the binary printed nothing
//! at all.

use serde_json::json;
use symbiotd::cliout::{
    alert_show, error_block, hint_for, integrity_line, json_is_clean, plan_block, risk_label,
    status_first_line, table, Style, MAX_STATUS_LINES,
};

fn a_status(alerts: u64, capturing: bool) -> serde_json::Value {
    json!({
        "capture": if capturing { "capturing" } else { "paused" },
        "alerts_open": alerts,
        "latency": {"net_ms": 0.4, "p50_us": {"net": 200}},
    })
}

// ------------------------------------------------- 1. status_first_line_and_length

#[test]
fn status_first_line_and_length() {
    let line = status_first_line(&a_status(0, true));
    assert_eq!(
        line,
        "Symbiot is protecting this machine. 0 alerts need you. \
         Capture on · net 0.4 ms · proc 0.2 ms."
    );

    // Singular, because "1 alerts need you" is the kind of detail that makes a
    // tool read as unfinished.
    assert!(status_first_line(&a_status(1, true)).contains("1 alert needs you"));
    assert!(status_first_line(&a_status(3, true)).contains("3 alerts need you"));

    // A paused Agent must NOT say it is protecting the machine. This is the
    // one sentence that must never be reassuring when it is not true.
    let paused = status_first_line(&a_status(0, false));
    assert!(paused.contains("NOT protecting"), "{paused}");
    assert!(paused.contains("Capture OFF"), "{paused}");
    assert!(!paused.contains("is protecting this machine"), "{paused}");

    // The budget is 15 lines total. Asserted as a number here and against the
    // real command in inc0.sh.
    assert_eq!(MAX_STATUS_LINES, 15);
}

// ------------------------------------------------------------- 2. integrity_line

#[test]
fn integrity_line_says_check_now_only_when_tampered() {
    assert_eq!(integrity_line(&[]), "Agent integrity: OK");

    // An unrelated open alert must not make integrity look bad: a user who
    // learns the line cries wolf will stop reading it.
    let unrelated = vec![json!({"detector": {"id": "net.beacon"}, "summary": {"what": "x"}})];
    assert_eq!(integrity_line(&unrelated), "Agent integrity: OK");

    let tampered = vec![json!({
        "detector": {"id": "agent.self_tamper"},
        "summary": {"what": "something changed /etc/symbiot/symbiotd.toml at 03:12"},
    })];
    let line = integrity_line(&tampered);
    assert!(line.starts_with("Agent integrity: CHECK NOW — "), "{line}");
    assert!(line.contains("/etc/symbiot/symbiotd.toml"), "{line}");
}

// -------------------------------------------------- 3. risk_labels_without_color

#[test]
fn risk_labels_without_color() {
    // The bracketed TEXT is the label. Colour is decoration around it, so the
    // same information survives a pipe, a log file and colour-blindness.
    for (level, want) in [("ACT NOW", "[ACT NOW]"), ("WATCH", "[WATCH]"), ("FYI", "[FYI]")] {
        assert_eq!(risk_label(level, Style::Plain), want);
        let coloured = risk_label(level, Style::Colour);
        assert!(coloured.contains(want), "colour must wrap the text: {coloured}");
        assert!(coloured.contains('\x1b'), "Colour style must emit an escape");
    }
    // Plain must carry NO escape at all.
    assert!(!risk_label("ACT NOW", Style::Plain).contains('\x1b'));

    // NO_COLOR wins over a terminal: it is the user saying so. Any value
    // counts, empty included, per the convention.
    assert_eq!(Style::detect(true, None), Style::Colour);
    assert_eq!(Style::detect(true, Some("")), Style::Plain);
    assert_eq!(Style::detect(true, Some("1")), Style::Plain);
    assert_eq!(Style::detect(false, None), Style::Plain);
}

// ------------------------------------------------------------ 4. alert_show_layout

#[test]
fn alert_show_layout() {
    let alert = json!({
        "title": "A program phoned an unknown host",
        "risk": "ACT NOW",
        "summary": {"what": "w", "why": "y", "todo": "t"},
        "rule": {"id": "net.unknown_dest"},
        "mitre": {"technique": "T1071.001"},
        "key_fields": {"destination.ip": "91.207.4.18", "process.name": "curl"},
    });
    let lines = alert_show(&alert, Style::Plain);
    let text = lines.join("\n");

    // The three plain lines come first and in the spec's order: someone who
    // cannot read a rule id still has to decide what to do.
    let what = lines.iter().position(|l| l.starts_with("What happened:")).unwrap();
    let why = lines.iter().position(|l| l.starts_with("Why it matters:")).unwrap();
    let todo = lines.iter().position(|l| l.starts_with("What to do:")).unwrap();
    let tech = lines.iter().position(|l| l == "Technical details").unwrap();
    assert!(what < why && why < todo, "the three lines must keep their order");
    assert!(todo < tech, "plain language comes BEFORE the technical block");

    // The technical block hides nothing (P7) — it is below, not instead.
    assert!(text.contains("net.unknown_dest"), "{text}");
    assert!(text.contains("T1071.001"), "{text}");
    assert!(text.contains("91.207.4.18"), "{text}");
    assert!(text.contains("[ACT NOW]"), "{text}");

    // A missing summary field must read as absent, not as an empty line that
    // looks like the Agent had nothing to say.
    let bare = alert_show(&json!({"title": "t", "risk": "FYI"}), Style::Plain);
    assert!(bare.iter().any(|l| l == "What happened: —"), "{bare:?}");
}

// ------------------------------------------------------- 5. table_truncation_wide

#[test]
fn table_truncation_wide() {
    let rows = vec![
        vec!["curl".into(), "/usr/bin/curl".into()],
        vec![
            "a-very-long-program-name-indeed".into(),
            "/opt/some/deeply/nested/path/to/a/binary".into(),
        ],
    ];
    let narrow = table(&["NAME", "PATH"], &rows, 40, false);

    // Fits, and nothing wraps: every row is one line and none exceeds the
    // width. A wrapped cell breaks the alignment of every row below it.
    assert_eq!(narrow.len(), 3, "header plus two rows, never more");
    for l in &narrow {
        assert!(l.chars().count() <= 40, "{} chars: {l}", l.chars().count());
    }
    assert!(narrow.join("\n").contains('…'), "something must be truncated here");

    // --wide turns truncation OFF rather than widening the terminal.
    let wide = table(&["NAME", "PATH"], &rows, 40, true);
    assert!(!wide.join("\n").contains('…'), "--wide must not truncate");
    assert!(
        wide.iter().any(|l| l.contains("/opt/some/deeply/nested/path/to/a/binary")),
        "the full value must survive --wide: {wide:?}"
    );

    // A table that already fits is left alone — truncation must not be
    // unconditional, or every narrow table would lose characters for nothing.
    let small = table(&["A", "B"], &[vec!["x".into(), "y".into()]], 40, false);
    assert!(!small.join("\n").contains('…'), "{small:?}");
}

// ------------------------------------------------------- 6. error_hints_all_codes

#[test]
fn error_hints_all_codes() {
    // Every code the tool API can return. "NOT_AUTHENTICATED" tells a
    // non-coder nothing; the command that fixes it tells them everything.
    // Each code must have its OWN hint, not merely a non-empty one. Checking
    // only for non-empty passed when an arm was deleted: the code fell through
    // to the catch-all, which returns a usable sentence that says nothing
    // about the actual problem. Found by deleting an arm and seeing this test
    // stay green.
    let fallback = hint_for("A_CODE_THAT_WILL_NEVER_EXIST");
    let mut seen: Vec<&str> = Vec::new();
    for code in [
        "NOT_AUTHENTICATED", "DENIED_BY_ACTOR", "RATE_LIMITED", "INVALID_ARGS",
        "NOT_FOUND", "PROTOCOL_VERSION", "INTERNAL", "NO_AGENT",
    ] {
        let hint = hint_for(code);
        assert!(!hint.is_empty(), "{code} has no hint");
        assert_ne!(
            hint, fallback,
            "{code} has no hint of its own — it falls through to the catch-all, \
             which tells the user nothing about this particular failure"
        );
        assert!(
            !seen.contains(&hint),
            "{code} shares its hint with another code: {hint}"
        );
        seen.push(hint);
        let block = error_block(code, "something went wrong");
        assert_eq!(block.len(), 3, "sentence, code, Try: — {block:?}");
        assert!(block[0].ends_with('.'), "the first line is a sentence: {:?}", block[0]);
        assert!(block[1].contains(code));
        assert!(block[2].starts_with("Try: "), "{:?}", block[2]);
    }
    // A code the Agent gains later must still produce a way forward rather
    // than an error with no next step.
    assert!(!hint_for("SOME_FUTURE_CODE").is_empty());
    // The sentence is not double-punctuated.
    assert_eq!(error_block("INTERNAL", "it broke.")[0], "it broke.");
}

// ------------------------------------------------------- 7. plan_requires_confirm

#[test]
fn plan_requires_confirm() {
    let plan = json!({
        "id": "pl-7",
        "title": "block an outbound destination",
        "steps": [
            {"describe": "add an nftables rule", "destructive": false},
            {"describe": "kill pid 4242", "destructive": true},
            {"describe": "delete /tmp/.sysupd", "reversible": false},
        ],
    });
    let lines = plan_block(&plan);
    let text = lines.join("\n");

    // Numbered steps, so a human can talk about "step 2".
    assert!(text.contains("1. add an nftables rule"), "{text}");
    assert!(text.contains("2. kill pid 4242"), "{text}");

    // DESTRUCTIVE is a TAG, not a colour, for the same reason risk labels are
    // text. Both the explicit flag and `reversible: false` earn it.
    assert_eq!(text.matches("DESTRUCTIVE").count(), 2, "{text}");
    assert!(
        !lines.iter().any(|l| l.contains("add an nftables") && l.contains("DESTRUCTIVE")),
        "a reversible step must NOT be tagged destructive: {text}"
    );

    // The last line is the confirm command, and it states that nothing ran.
    let last = lines.last().unwrap();
    assert!(last.contains("Nothing has run."), "{last}");
    assert!(last.ends_with("symbiot plans confirm pl-7"), "{last}");
}

// --------------------------------------------------------------- 8. json_clean

#[test]
fn json_clean() {
    assert!(json_is_clean(r#"{"capture":"capturing"}"#));
    // A decorated string in the JSON path makes the output unparseable for the
    // script that depends on it.
    assert!(!json_is_clean("Symbiot is protecting this machine."));
    // And an escape code is not acceptable even inside valid JSON.
    assert!(!json_is_clean("{\"risk\":\"\x1b[31m[ACT NOW]\x1b[0m\"}"));
    // The real risk label must be safe to embed.
    let doc = serde_json::to_string(&json!({"risk": risk_label("ACT NOW", Style::Plain)})).unwrap();
    assert!(json_is_clean(&doc), "{doc}");
}
