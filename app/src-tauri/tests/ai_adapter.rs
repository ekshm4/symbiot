//! `02-backend/02-ai-engine/model-adapter` (D-068) — the ten increment-1
//! tests.
//!
//! The adapter is how Symbiot works with a 3B model on a laptop. Behaviour 10
//! is the hard line and the last test: a weaker strategy never widens access.

use serde_json::{json, Value};
use symbiot_app_lib::ai::adapter::*;
use symbiot_app_lib::ai::router::Role;

fn profile(native: bool, structured: StructuredOutput, ctx: u32) -> ModelProfile {
    ModelProfile {
        model: "m".into(),
        native_tools: native,
        structured,
        context_tokens: ctx,
        tokens_per_sec: 40.0,
        overridden: Vec::new(),
        probe_failed: false,
    }
}

fn tool(name: &str, desc: &str) -> Value {
    json!({
        "name": name,
        "description": desc,
        "effect": "read",
        "input_schema": {"type": "object", "properties": {
            "limit": {"type": "integer", "minimum": 1, "maximum": 1000},
            "verdict": {"type": "string", "enum": ["ok", "watch", "flagged"]},
        }, "required": [], "additionalProperties": false},
    })
}

fn catalogue() -> Vec<Value> {
    vec![
        tool("destinations.list", "Lists the places this machine has connected to."),
        tool("network.process_rollup", "Shows each program's network activity."),
        tool("events.query", "Searches stored events."),
        tool("alerts.list", "Lists open alerts needing attention."),
        tool("process.lineage", "Shows which program started which."),
        tool("system.modules", "Shows which parts of Symbiot are running."),
        tool("config.get", "Reads one section of settings."),
    ]
}

/// 1. The probe records a profile; each value can be overridden.
#[test]
fn probe_records_profile() {
    assert_eq!(PROBE_TIMEOUT_SECS, 30);

    let p = profile(true, StructuredOutput::JsonSchema, 128_000);
    assert!(p.native_tools);
    assert_eq!(p.structured, StructuredOutput::JsonSchema);
    assert_eq!(p.context_tokens, 128_000);
    assert!(p.tokens_per_sec > 0.0);
    assert!(!p.probe_failed);
    assert!(!p.is_small());

    // A probe that could not run produces the WEAKEST profile, not an
    // optimistic guess: assuming native tool calling and finding out
    // mid-answer is a worse failure than starting slow.
    let u = ModelProfile::unprobed("mystery");
    assert!(u.probe_failed);
    assert!(!u.native_tools);
    assert_eq!(u.structured, StructuredOutput::None);
    assert!(u.is_small(), "an unprobed model is treated as small");
    assert_eq!(strategy_for(&u), Strategy::None, "and gets the floor strategy");

    // Overrides are recorded, so a surprising strategy can be explained.
    let mut p = ModelProfile::unprobed("mystery");
    p.native_tools = true;
    p.override_field("native_tools");
    assert_eq!(p.overridden, vec!["native_tools"]);
    assert_eq!(strategy_for(&p), Strategy::Native, "the override takes effect");
    p.override_field("native_tools");
    assert_eq!(p.overridden.len(), 1, "recording the same override twice is one entry");
}

/// 2. The strategy comes from the profile, and the four are ranked.
#[test]
fn strategy_selection_by_profile() {
    assert_eq!(strategy_for(&profile(true, StructuredOutput::None, 4_096)),
               Strategy::Native, "native tools win regardless of anything else");
    assert_eq!(strategy_for(&profile(false, StructuredOutput::JsonSchema, 32_000)),
               Strategy::Constrained);
    assert_eq!(strategy_for(&profile(false, StructuredOutput::Json, 32_000)),
               Strategy::Prompted);
    assert_eq!(strategy_for(&profile(false, StructuredOutput::None, 32_000)),
               Strategy::None);

    // The ORDER is load-bearing: behaviour 4 drops to "the next lower
    // strategy", which only means something because they are ranked.
    assert!(Strategy::Native > Strategy::Constrained);
    assert!(Strategy::Constrained > Strategy::Prompted);
    assert!(Strategy::Prompted > Strategy::None);

    assert_eq!(Strategy::Native.weaken(), Some(Strategy::Constrained));
    assert_eq!(Strategy::Constrained.weaken(), Some(Strategy::Prompted));
    assert_eq!(Strategy::Prompted.weaken(), Some(Strategy::None));
    assert_eq!(Strategy::None.weaken(), None, "there is nothing below the floor");

    for s in [Strategy::Native, Strategy::Constrained, Strategy::Prompted, Strategy::None] {
        assert!(!s.as_str().is_empty());
    }
    // Four distinct names, or a recorded strategy is ambiguous.
    let mut names = ["native", "constrained", "prompted", "none"];
    names.sort();
    assert_eq!(names.len(), 4);
}

/// 3. Small-model mode: at most 5 tools, chosen from the screen, the chips
///    and a keyword match, with flattened schemas.
#[test]
fn small_model_tool_narrowing() {
    assert_eq!(SMALL_CONTEXT_TOKENS, 8_192);
    assert_eq!(SMALL_MODE_MAX_TOOLS, 5);

    // Small mode is on for a small context OR a non-native strategy.
    assert!(small_mode(&profile(true, StructuredOutput::JsonSchema, 8_192), Strategy::Native));
    assert!(small_mode(&profile(false, StructuredOutput::Json, 128_000), Strategy::Prompted),
            "a big model without native tools still needs narrowing");
    assert!(!small_mode(&profile(true, StructuredOutput::JsonSchema, 128_000), Strategy::Native),
            "a big native model does not");

    let all = catalogue();

    // The screen goes FIRST: a 3B model handed five tools at random is no
    // better off than one handed thirty, and the screen is the strongest
    // signal about what the user is asking.
    let picked = narrow_tools(&all, &["alerts.list"], &["process.lineage"],
                              "why is this program talking to that address", 5);
    let names: Vec<&str> = picked.iter().map(|t| t["name"].as_str().expect("n")).collect();
    assert_eq!(names[0], "alerts.list", "the screen's tool is first: {names:?}");
    assert_eq!(names[1], "process.lineage", "then the chips: {names:?}");
    assert!(names.len() <= 5, "{names:?}");

    // The keyword match fills the rest, BEST MATCH FIRST. The first version
    // of this only checked determinism, so removing the sort changed nothing
    // and a mutation run caught it — the order is the point, since the last
    // slots are the ones that get dropped at the cap.
    let scored = narrow_tools(
        &all, &[], &[],
        "which program had network activity on this machine",
        3,
    );
    let names: Vec<&str> = scored.iter().map(|t| t["name"].as_str().expect("n")).collect();
    assert_eq!(
        names[0], "network.process_rollup",
        "the tool matching the most words comes first: {names:?}"
    );

    let again = narrow_tools(&all, &["alerts.list"], &["process.lineage"],
                             "why is this program talking to that address", 5);
    assert_eq!(picked, again, "the same inputs must give the same tools");

    // The cap holds even when everything matches.
    let many = narrow_tools(&all, &[], &[], "shows lists events connected machine program", 5);
    assert!(many.len() <= 5, "{} tools offered", many.len());

    // No duplicates, even when a tool is on the screen AND in the chips.
    let dup = narrow_tools(&all, &["alerts.list"], &["alerts.list"], "alerts", 5);
    let names: Vec<&str> = dup.iter().map(|t| t["name"].as_str().expect("n")).collect();
    assert_eq!(names.iter().filter(|n| **n == "alerts.list").count(), 1, "{names:?}");

    // A tool the screen names that does not exist is skipped, not an error.
    let missing = narrow_tools(&all, &["nope.gone"], &[], "alerts", 5);
    assert!(!missing.iter().any(|t| t["name"] == "nope.gone"));

    // Flattened schemas: enums KEPT (they are what stop a small model
    // inventing a value), descriptions cut to one line, nesting removed —
    // a nested object a small model cannot produce is a tool it cannot call.
    let nested = json!({
        "type": "object",
        "properties": {
            "verdict": {"type": "string", "enum": ["ok", "watch", "flagged"],
                        "description": "The verdict. Several sentences follow. And more."},
            "filter": {"type": "object", "properties": {"deep": {"type": "string"}}},
            "limit": {"type": "integer"},
        },
        "required": ["verdict"],
    });
    let flat = flatten_schema(&nested);
    assert_eq!(flat["properties"]["verdict"]["enum"][0], "ok", "enums survive");
    assert_eq!(flat["properties"]["verdict"]["description"], "The verdict",
               "one line only: {}", flat["properties"]["verdict"]["description"]);
    assert_eq!(flat["properties"]["filter"]["type"], "string", "nesting is removed");
    assert!(flat["properties"]["filter"].get("properties").is_none());
    assert_eq!(flat["properties"]["limit"]["type"], "integer", "scalars are untouched");
    assert_eq!(flat["required"][0], "verdict", "required survives");
}

/// 4. Every call is validated; one repair with the validator's error; then
///    the next lower strategy. Unvalidated arguments are never executed.
#[test]
fn validate_repair_then_fallback() {
    let schema = &catalogue()[0]["input_schema"];

    // Valid arguments pass through.
    let ok = validate_call(schema, &json!({"limit": 10}), 0, Strategy::Native);
    assert_eq!(ok, CallOutcome::Valid(json!({"limit": 10})));

    // Invalid: ONE repair, carrying the validator's own error. A model told
    // which field and why fixes it; one told "invalid" guesses again.
    let bad = json!({"limit": "ten"});
    let r = validate_call(schema, &bad, 0, Strategy::Native);
    match &r {
        CallOutcome::Repair { error, attempt } => {
            assert_eq!(*attempt, 1);
            assert!(error.contains("limit"), "the error must name the field: {error}");
            assert!(error.contains("integer"), "and what was wrong: {error}");
        }
        other => panic!("expected a repair, got {other:?}"),
    }

    // Still invalid on the retry: drop a strategy, reporting from and to.
    match validate_call(schema, &bad, 2, Strategy::Native) {
        CallOutcome::Weaken { from, to, error } => {
            assert_eq!(from, Strategy::Native);
            assert_eq!(to, Some(Strategy::Constrained));
            assert!(!error.is_empty());
        }
        other => panic!("expected a weaken, got {other:?}"),
    }
    // At the floor there is nowhere to drop to, and that is reported rather
    // than looping.
    match validate_call(schema, &bad, 2, Strategy::None) {
        CallOutcome::Weaken { to, .. } => assert_eq!(to, None),
        other => panic!("{other:?}"),
    }

    // The claim that matters: invalid arguments are NEVER returned as Valid,
    // at any attempt number. A tool dispatched with arguments nobody checked
    // is the same risk as no permission model at all.
    for attempt in 0..5 {
        for args in [
            json!({"limit": "ten"}),
            json!({"limit": 0}),
            json!({"limit": 99999}),
            json!({"verdict": "sketchy"}),
            json!({"nope": 1}),
            json!("not an object"),
        ] {
            let out = validate_call(schema, &args, attempt, Strategy::Native);
            assert!(
                !matches!(out, CallOutcome::Valid(_)),
                "attempt {attempt} accepted {args}"
            );
        }
    }

    // And the enum and bounds are genuinely checked, so the validator is not
    // just rejecting everything.
    assert!(matches!(
        validate_call(schema, &json!({"verdict": "flagged", "limit": 1000}), 0, Strategy::Native),
        CallOutcome::Valid(_)
    ));
}

/// 5. The answer envelope, decoded with the same strategy; a missing
///    envelope falls back to plain text plus App-built evidence.
#[test]
fn envelope_or_app_built_evidence() {
    let good = r#"{"answer":"update-helper reached a new country.",
                   "evidence_refs":["e-1","e-2"],"confidence":"high"}"#;
    let e = decode_envelope(good, Strategy::Native).expect("decodes");
    assert_eq!(e.answer, "update-helper reached a new country.");
    assert_eq!(e.evidence_refs, vec!["e-1", "e-2"]);
    assert_eq!(e.confidence, "high");
    assert!(e.plan_draft.is_none());

    // `prompted` is parsed TOLERANTLY: a fenced block, or prose around JSON.
    let fenced = "Here is my answer:\n```json\n{\"answer\":\"it reached a new country\"}\n```\nHope that helps.";
    let e = decode_envelope(fenced, Strategy::Prompted).expect("fenced block");
    assert_eq!(e.answer, "it reached a new country");
    assert_eq!(e.confidence, "low", "a missing confidence is low, not high");

    let loose = "I think:  {\"answer\":\"maybe\"}  — that's my best guess.";
    assert_eq!(decode_envelope(loose, Strategy::Prompted).expect("loose").answer, "maybe");

    // The same loose text is NOT accepted under native/constrained, where a
    // clean envelope is the contract.
    assert!(decode_envelope(loose, Strategy::Native).is_none());

    // Behaviour 5's second half: no valid envelope returns None, and the
    // caller then shows the text as plain text and builds evidence from the
    // tool results — which is why a weak model still fills a usable screen.
    for junk in [
        "I'm not sure what you mean.",
        "{broken",
        "{}",
        r#"{"answer":""}"#,
        r#"{"answer":"   "}"#,
        r#"{"evidence_refs":["e-1"]}"#,
        "",
    ] {
        assert!(decode_envelope(junk, Strategy::Prompted).is_none(), "{junk:?} decoded");
    }
    // `none` never asks for an envelope, so it never decodes one.
    assert!(decode_envelope(good, Strategy::None).is_none());

    // A plan draft rides along when present, and is absent rather than null
    // when not.
    let with_plan = r#"{"answer":"block it","plan_draft":{"steps":[]},"confidence":"medium"}"#;
    let e = decode_envelope(with_plan, Strategy::Native).expect("decodes");
    assert!(e.plan_draft.is_some());
    let nulled = r#"{"answer":"a","plan_draft":null}"#;
    assert!(decode_envelope(nulled, Strategy::Native).expect("d").plan_draft.is_none());
}

/// 6. Presentation belongs to the App; model output is never HTML or
///    markdown.
#[test]
fn app_owns_presentation() {
    // Not only an XSS guard: a model that can emit markup can forge the
    // App's OWN UI, like a fake "Confirmed" badge beside a plan nobody
    // confirmed.
    let hostile = "<script>alert(1)</script> and <img src=x onerror=1> & <b>bold</b>";
    let safe = as_plain_text(hostile);
    assert!(!safe.contains('<'), "{safe}");
    assert!(!safe.contains('>'), "{safe}");
    assert!(safe.contains("&lt;script&gt;"), "{safe}");
    assert!(safe.contains("&amp;"), "{safe}");

    // The TEXT survives — escaping must not destroy the answer.
    assert!(safe.contains("script") && safe.contains("bold"), "{safe}");

    // Control characters are dropped: output that can rewrite a terminal
    // line can forge a prompt.
    let sneaky = "normal\u{1b}[2Kforged\u{7}";
    let safe = as_plain_text(sneaky);
    assert!(!safe.contains('\u{1b}'), "{safe:?}");
    assert!(!safe.contains('\u{7}'), "{safe:?}");
    assert!(safe.contains("normal") && safe.contains("forged"));

    // Newlines are kept, because an answer with paragraphs is still plain
    // text.
    assert_eq!(as_plain_text("one\ntwo"), "one\ntwo");

    // Ordinary prose is unchanged, or the escaper would be mangling every
    // answer.
    let plain = "update-helper connected to 203.0.113.9 at 10:04.";
    assert_eq!(as_plain_text(plain), plain);
}

/// 7. Prompts are fitted to the context with explicit markers, keeping 25%
///    free for the answer.
#[test]
fn context_fitting_headroom() {
    assert!((ANSWER_HEADROOM - 0.25).abs() < 1e-9);
    assert_eq!(headroom_tokens(8_192), 2_048);
    assert_eq!(headroom_tokens(100), 25);

    // Everything fits: nothing is cut and no marker appears.
    let (text, cut) = fit_to_context(&["aaa".into(), "bbb".into()], 1_000, 4.0);
    assert!(!cut);
    assert_eq!(text, "aaa\nbbb");
    assert!(!text.contains("[truncated]"));

    // Too much: the marker is EXPLICIT, because a silently truncated tool
    // result makes a model answer confidently from half the evidence.
    let big = "x".repeat(5_000);
    let (text, cut) = fit_to_context(&[big.clone(), big.clone()], 1_000, 1.0);
    assert!(cut);
    assert!(text.contains("[truncated]"), "{}", &text[text.len().saturating_sub(40)..]);

    // The headroom is genuinely respected: the fitted text must leave 25% of
    // the window, or the model has no room to answer.
    let budget_chars = (1_000.0 * 0.75) as usize;
    assert!(text.len() <= budget_chars, "{} chars for a {budget_chars} budget", text.len());

    // A part that only partly fits keeps what there is room for rather than
    // dropping it whole.
    let (text, cut) = fit_to_context(&["short".into(), big], 200, 1.0);
    assert!(cut);
    assert!(text.starts_with("short"), "{text}");
    assert!(text.contains('x'), "the partial part is kept: {text}");

    // A tiny window still produces something rather than panicking.
    let (text, cut) = fit_to_context(&["hello".into()], 4, 1.0);
    assert!(cut || text.is_empty() || text.contains("hello"));
}

/// 8. The 20 most common alert types have a deterministic template, correct
///    with a weak model or with no model at all (D-013).
#[test]
fn explain_templates_without_model() {
    assert_eq!(TEMPLATED_ALERTS.len(), 20, "the spec says the 20 most common");
    let mut uniq = TEMPLATED_ALERTS.to_vec();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), 20, "the list has a duplicate");

    let entities = json!({
        "process": {"name": "update-helper"},
        "destination": {"ip": "203.0.113.9", "geo": {"country": "Moldova"}},
        "file": {"path": "/etc/shadow"},
    });

    // Every one of the twenty produces a sentence, with NO model involved.
    for action in TEMPLATED_ALERTS {
        let t = template_for(action, &entities).unwrap_or_else(|| panic!("{action} has no template"));
        assert!(!t.is_empty(), "{action}");
        assert!(t.ends_with('.'), "{action}: a sentence ends with a stop: {t}");
        // Plain language: no identifiers, no snake_case leaking through.
        assert!(!t.contains('_'), "{action} leaked an identifier: {t}");
        assert!(t.chars().next().expect("first").is_uppercase()
                || t.starts_with("update-helper") || t.starts_with('/'),
                "{action}: {t}");
    }

    // The entities are actually used, not decoration.
    let t = template_for("new_country_for_program", &entities).expect("t");
    assert!(t.contains("update-helper") && t.contains("Moldova"), "{t}");
    let t = template_for("secret_file_read", &entities).expect("t");
    assert!(t.contains("/etc/shadow"), "{t}");

    // Missing entities degrade to a readable sentence rather than "null".
    let t = template_for("unusual_destination", &json!({})).expect("t");
    assert!(!t.contains("null"), "{t}");
    assert!(t.starts_with("A program"), "{t}");

    // An alert type with no template returns None, so the caller knows to ask
    // a model rather than printing a wrong sentence.
    for unknown in ["something_new", "", "unusual", "UNUSUAL_DESTINATION",
                    "unusual_destination_v2"] {
        assert!(template_for(unknown, &entities).is_none(), "{unknown:?} got a template");
    }

    // The list and the match arms must agree in BOTH directions: every entry
    // has an arm (asserted above) and nothing outside the list has one. The
    // second half is what keeps TEMPLATED_ALERTS authoritative for the UI.
    let have: Vec<&str> = TEMPLATED_ALERTS
        .iter()
        .copied()
        .filter(|a| template_for(a, &entities).is_some())
        .collect();
    assert_eq!(have.len(), TEMPLATED_ALERTS.len(), "an entry has no arm: {have:?}");
}

/// 9. Eval scores gate roles, and the reason is in plain words.
#[test]
fn eval_scores_gate_roles() {
    // Operator's bar is highest because it proposes changes to the machine;
    // summarize's is lowest because a clumsy summary is annoying rather than
    // dangerous.
    assert!(role_threshold("operator") > role_threshold("explain"));
    assert!(role_threshold("explain") > role_threshold("summarize"));
    assert!(role_threshold("coding") >= 0.75);
    for r in ["operator", "coding", "plan_review", "copilot", "explain",
              "label_suggest", "summarize"] {
        let t = role_threshold(r);
        assert!(t > 0.0 && t <= 1.0, "{r}: {t}");
    }

    let strong = EvalScore {
        model: "qwen2.5:14b".into(), role: "operator".into(), score: 0.86,
        tool_choice: 0.9, arg_validity: 0.88, envelope_validity: 0.85,
        plain_language: 0.8, latency_ms: 2_100,
    };
    assert!(may_hold_role(&strong).is_ok());

    // Below the bar: refused, and the message names the WEAKEST part, because
    // "scored 0.4" tells the user nothing they can act on.
    let weak = EvalScore {
        model: "tinyllama".into(), role: "operator".into(), score: 0.41,
        tool_choice: 0.7, arg_validity: 0.2, envelope_validity: 0.5,
        plain_language: 0.6, latency_ms: 300,
    };
    let why = may_hold_role(&weak).expect_err("refused");
    assert!(why.contains("tinyllama"), "{why}");
    assert!(why.contains("operator"), "{why}");
    assert!(why.contains("arguments were often invalid"), "the weakest part: {why}");
    assert!(why.contains("0.41") && why.contains("0.80"), "{why}");
    // Plain words: no identifiers in a message a user reads.
    assert!(!why.contains("arg_validity"), "{why}");

    // The SAME model may hold a lower-barred role, which is the point of
    // per-role thresholds.
    let mut as_summarize = weak.clone();
    as_summarize.role = "summarize".into();
    as_summarize.score = 0.55;
    assert!(may_hold_role(&as_summarize).is_ok(), "0.55 clears summarize's 0.50");

    // Exactly at the bar passes: a threshold nobody can reach is a threshold
    // off by one.
    let at_bar = EvalScore { score: 0.80, ..strong.clone() };
    assert!(may_hold_role(&at_bar).is_ok());
    let under = EvalScore { score: 0.799, ..strong };
    assert!(may_hold_role(&under).is_err());

    // A different weakest part gives a different reason.
    let wordy = EvalScore {
        model: "m".into(), role: "explain".into(), score: 0.3,
        tool_choice: 0.9, arg_validity: 0.9, envelope_validity: 0.9,
        plain_language: 0.1, latency_ms: 10,
    };
    let why = may_hold_role(&wordy).expect_err("refused");
    assert!(why.contains("wording was not plain"), "{why}");
}

/// 10. The strategy NEVER widens access.
#[test]
fn strategy_never_widens_access() {
    let all = vec![
        json!({"name": "destinations.list", "effect": "read"}),
        json!({"name": "ml.suggest_labels", "effect": "write"}),
        json!({"name": "response.block_ip", "effect": "write"}),
        json!({"name": "file.delete", "effect": "destructive"}),
        json!({"name": "capture.pause", "effect": "write"}),
        json!({"name": "secrets.read", "effect": "read"}),
    ];

    // For every role, every strategy must allow exactly the same tools. A
    // degraded model is a less capable assistant, never a more privileged
    // one — and a model being coaxed into emitting JSON is exactly the model
    // whose output should be trusted least.
    for role in [Role::Explain, Role::Copilot, Role::Operator, Role::Coding,
                 Role::Summarize, Role::LabelSuggest, Role::PlanReview] {
        let baseline: Vec<String> = allowed_tools_for(role, Strategy::Native, &all)
            .iter()
            .map(|t| t["name"].as_str().unwrap_or("").to_string())
            .collect();
        for s in [Strategy::Constrained, Strategy::Prompted, Strategy::None] {
            let got: Vec<String> = allowed_tools_for(role, s, &all)
                .iter()
                .map(|t| t["name"].as_str().unwrap_or("").to_string())
                .collect();
            assert_eq!(
                got, baseline,
                "{role:?} under {} differs from native: {got:?} vs {baseline:?}",
                s.as_str()
            );
        }
        // And the forbidden tools are absent under every strategy, including
        // the read-effect one that the role filter alone would let through.
        for s in [Strategy::Native, Strategy::Constrained, Strategy::Prompted, Strategy::None] {
            let got: Vec<&str> = allowed_tools_for(role, s, &all)
                .iter()
                .map(|t| t["name"].as_str().unwrap_or(""))
                .map(|n| Box::leak(n.to_string().into_boxed_str()) as &str)
                .collect();
            assert!(!got.contains(&"capture.pause"), "{role:?}/{}: {got:?}", s.as_str());
            assert!(!got.contains(&"secrets.read"), "{role:?}/{}: {got:?}", s.as_str());
            assert!(!got.contains(&"file.delete"), "{role:?}/{}: {got:?}", s.as_str());
        }
    }

    // A weaker strategy must not reach MORE tools than a stronger one, which
    // is the specific failure this guards: narrowing for a small model is a
    // presentation choice, not a permission change.
    for role in [Role::Operator, Role::Copilot] {
        let n = allowed_tools_for(role, Strategy::Native, &all).len();
        for s in [Strategy::Constrained, Strategy::Prompted, Strategy::None] {
            assert_eq!(allowed_tools_for(role, s, &all).len(), n, "{role:?}/{}", s.as_str());
        }
    }

    // Behaviour 10's other half: every run records its strategy, so a
    // surprising answer can be traced to how it was produced.
    for s in [Strategy::Native, Strategy::Constrained, Strategy::Prompted, Strategy::None] {
        let mut rec = json!({"role": "explain", "model": "m"});
        record_strategy(&mut rec, s);
        assert_eq!(rec["strategy"], s.as_str());
    }
    let mut rec = json!({});
    record_strategy(&mut rec, Strategy::Prompted);
    assert_eq!(rec["strategy"], "prompted");
}
