//! Model adapter — `02-backend/02-ai-engine/model-adapter` (D-068).
//!
//! Symbiot has to work with whatever model the user already runs, including a
//! 3B model on a laptop with no native tool calling. The adapter is how: it
//! probes what a model can do, picks the weakest strategy that still works,
//! narrows what it is asked to handle, and validates everything it says
//! before anything happens.
//!
//! Behaviour 10 is the one that holds it together, and it is a hard line: a
//! weaker strategy NEVER widens access. Roles, allowed tools and
//! PLAN → CONFIRM → EXECUTE are identical whether the model has a native tool
//! API or is being coaxed into emitting a fenced JSON block. A degraded model
//! is a less capable assistant, never a more privileged one.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Behaviour 1's probe budget.
pub const PROBE_TIMEOUT_SECS: u64 = 30;
/// Behaviour 3's thresholds.
pub const SMALL_CONTEXT_TOKENS: u32 = 8_192;
pub const SMALL_MODE_MAX_TOOLS: usize = 5;
/// Behaviour 7: keep at least this much of the window free for the answer.
pub const ANSWER_HEADROOM: f64 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StructuredOutput {
    JsonSchema,
    Json,
    None,
}

/// Behaviour 2's four strategies, strongest first. The ORDER is load-bearing:
/// behaviour 4 drops to "the next lower strategy", which is only meaningful
/// because they are ranked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy {
    /// The App runs the read tools itself and asks the model only for wording.
    None,
    /// A fenced JSON block in plain text, parsed tolerantly.
    Prompted,
    /// One call per turn as {"tool","args"} under a constrained decode.
    Constrained,
    /// The provider's own tool API.
    Native,
}

impl Strategy {
    pub fn as_str(self) -> &'static str {
        match self {
            Strategy::Native => "native",
            Strategy::Constrained => "constrained",
            Strategy::Prompted => "prompted",
            Strategy::None => "none",
        }
    }

    /// Behaviour 4: the next weaker strategy, or None at the bottom.
    pub fn weaken(self) -> Option<Strategy> {
        match self {
            Strategy::Native => Some(Strategy::Constrained),
            Strategy::Constrained => Some(Strategy::Prompted),
            Strategy::Prompted => Some(Strategy::None),
            Strategy::None => None,
        }
    }
}

/// Behaviour 1's profile. Every field can be overridden, because a probe is a
/// measurement and measurements are sometimes wrong — but an override is
/// recorded so a surprising strategy can be explained.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelProfile {
    pub model: String,
    pub native_tools: bool,
    pub structured: StructuredOutput,
    pub context_tokens: u32,
    pub tokens_per_sec: f64,
    /// Which fields a human set by hand.
    pub overridden: Vec<String>,
    /// The probe failed or timed out; the profile is the conservative default
    /// rather than an optimistic guess.
    pub probe_failed: bool,
}

impl ModelProfile {
    /// What a model is assumed to be when the probe could not run. The
    /// weakest everything: assuming native tool calling and then finding out
    /// mid-answer is a worse failure than starting slow.
    pub fn unprobed(model: &str) -> Self {
        Self {
            model: model.to_string(),
            native_tools: false,
            structured: StructuredOutput::None,
            context_tokens: 4_096,
            tokens_per_sec: 0.0,
            overridden: Vec::new(),
            probe_failed: true,
        }
    }

    pub fn override_field(&mut self, field: &str) {
        if !self.overridden.iter().any(|f| f == field) {
            self.overridden.push(field.to_string());
        }
    }

    pub fn is_small(&self) -> bool {
        self.context_tokens <= SMALL_CONTEXT_TOKENS
    }
}

/// Behaviour 2: the strategy a profile earns.
pub fn strategy_for(p: &ModelProfile) -> Strategy {
    if p.native_tools {
        return Strategy::Native;
    }
    match p.structured {
        // A schema-constrained decode cannot produce malformed JSON, which is
        // what makes `constrained` worth more than `prompted`.
        StructuredOutput::JsonSchema => Strategy::Constrained,
        StructuredOutput::Json => Strategy::Prompted,
        // Nothing structured at all: the App does the work and asks only for
        // words. This is the floor, and it still answers.
        StructuredOutput::None => Strategy::None,
    }
}

/// Behaviour 3: small-model mode narrows how many tools are offered.
pub fn small_mode(p: &ModelProfile, s: Strategy) -> bool {
    p.is_small() || s != Strategy::Native
}

/// Behaviour 3's selection. Screen tools first, then context chips, then a
/// keyword match, capped at five.
///
/// Order matters more than the cap: a 3B model handed five tools at random is
/// no better off than one handed thirty. The screen is the strongest signal
/// about what the user is asking, so it goes first.
pub fn narrow_tools(
    all: &[Value],
    screen_tools: &[&str],
    chip_tools: &[&str],
    question: &str,
    max: usize,
) -> Vec<Value> {
    let name_of = |t: &Value| t["name"].as_str().unwrap_or("").to_string();
    let mut picked: Vec<Value> = Vec::new();
    let mut take = |want: &str, picked: &mut Vec<Value>| {
        if picked.len() >= max {
            return;
        }
        if picked.iter().any(|p| name_of(p) == want) {
            return;
        }
        if let Some(t) = all.iter().find(|t| name_of(t) == want) {
            picked.push(t.clone());
        }
    };
    for s in screen_tools {
        take(s, &mut picked);
    }
    for c in chip_tools {
        take(c, &mut picked);
    }
    // Keyword intent: a word from the question appearing in the tool's name
    // or description. Crude on purpose — a wrong guess costs one of five
    // slots, and the screen and chips have already had first claim.
    let q = question.to_lowercase();
    let words: Vec<&str> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 4)
        .collect();
    let mut scored: Vec<(usize, String)> = all
        .iter()
        .map(|t| {
            let hay = format!(
                "{} {}",
                name_of(t),
                t["description"].as_str().unwrap_or("")
            )
            .to_lowercase();
            (words.iter().filter(|w| hay.contains(**w)).count(), name_of(t))
        })
        .filter(|(n, _)| *n > 0)
        .collect();
    // Highest score first, then by name so the result is deterministic.
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for (_, name) in scored {
        take(&name, &mut picked);
    }
    picked
}

/// Behaviour 3: flatten a schema for a small model — enums kept, one-line
/// descriptions, nesting removed.
///
/// A nested schema is the thing small models get wrong most often, and a
/// nested object they cannot produce is a tool they cannot call at all.
pub fn flatten_schema(schema: &Value) -> Value {
    let mut props = serde_json::Map::new();
    if let Some(o) = schema["properties"].as_object() {
        for (k, v) in o {
            let ty = v["type"].as_str().unwrap_or("string");
            let mut flat = json!({"type": if ty == "object" || ty == "array" { "string" } else { ty }});
            if let Some(e) = v.get("enum") {
                flat["enum"] = e.clone();
            }
            // One line. A paragraph in a tool description eats the context
            // the answer needs.
            if let Some(d) = v["description"].as_str() {
                let one = d.split(['.', '\n']).next().unwrap_or(d).trim();
                flat["description"] = json!(one);
            }
            props.insert(k.clone(), flat);
        }
    }
    json!({
        "type": "object",
        "properties": Value::Object(props),
        "required": schema["required"].clone(),
    })
}

/// Behaviour 4's outcome.
#[derive(Debug, Clone, PartialEq)]
pub enum CallOutcome {
    /// Validated; safe to dispatch.
    Valid(Value),
    /// Invalid, and this is the repair prompt to send once.
    Repair { error: String, attempt: u32 },
    /// Invalid twice: drop to the weaker strategy.
    Weaken { from: Strategy, to: Option<Strategy>, error: String },
}

/// Behaviour 4: validate, one repair, then weaken. Unvalidated arguments are
/// NEVER returned as Valid, which is the whole point — a tool dispatched with
/// arguments nobody checked is the same risk as no permission model at all.
pub fn validate_call(
    schema: &Value,
    args: &Value,
    attempt: u32,
    strategy: Strategy,
) -> CallOutcome {
    match crate::ai::adapter_validate(schema, args) {
        Ok(()) => CallOutcome::Valid(args.clone()),
        Err(e) => {
            if attempt < 2 {
                // The repair prompt carries the VALIDATOR's error, not a
                // generic "that was wrong": a model told which field and why
                // fixes it, one told "invalid" guesses again.
                CallOutcome::Repair { error: e, attempt: attempt + 1 }
            } else {
                CallOutcome::Weaken { from: strategy, to: strategy.weaken(), error: e }
            }
        }
    }
}

/// Behaviour 5's envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnswerEnvelope {
    /// Plain sentences. Never markdown or HTML — behaviour 6.
    pub answer: String,
    pub evidence_refs: Vec<String>,
    pub plan_draft: Option<Value>,
    pub confidence: String,
}

/// Behaviour 5: decode an envelope, tolerantly for `prompted`.
///
/// Returns None when nothing valid arrived, and the caller then shows the
/// model's text as plain text and builds the evidence from the tool results
/// itself — which is behaviour 5's second half and the reason a weak model
/// still produces a usable screen.
pub fn decode_envelope(text: &str, strategy: Strategy) -> Option<AnswerEnvelope> {
    let candidate = match strategy {
        Strategy::Native | Strategy::Constrained => text.trim().to_string(),
        // Tolerant: find the fenced block, or the first {...} span.
        Strategy::Prompted => {
            let fenced = text
                .split("```")
                .map(|s| s.trim_start_matches("json").trim())
                .find(|s| s.starts_with('{'));
            match fenced {
                Some(f) => f.to_string(),
                None => {
                    let start = text.find('{')?;
                    let end = text.rfind('}')?;
                    if end <= start {
                        return None;
                    }
                    text[start..=end].to_string()
                }
            }
        }
        // `none` never asks for an envelope.
        Strategy::None => return None,
    };
    let v: Value = serde_json::from_str(&candidate).ok()?;
    let answer = v["answer"].as_str()?.trim().to_string();
    if answer.is_empty() {
        return None;
    }
    Some(AnswerEnvelope {
        answer,
        evidence_refs: v["evidence_refs"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
            .unwrap_or_default(),
        plan_draft: v.get("plan_draft").filter(|p| !p.is_null()).cloned(),
        confidence: v["confidence"].as_str().unwrap_or("low").to_string(),
    })
}

/// Behaviour 6: the App renders. Model text is never HTML or markdown, so it
/// is escaped to plain text before it reaches a view.
///
/// This is not only an XSS guard — a model that emits `<img src=x>` or a
/// markdown link is also a model that can forge the APP's own UI, like a fake
/// "Confirmed" badge beside a plan nobody confirmed.
pub fn as_plain_text(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '&' => "&amp;".to_string(),
            // Control characters would let output rewrite a terminal line.
            c if c.is_control() && c != '\n' => String::new(),
            c => c.to_string(),
        })
        .collect()
}

/// Behaviour 7: fit tool results to the context, keeping headroom free.
///
/// Returns the fitted text and whether anything was cut. The marker is
/// EXPLICIT because a silently truncated tool result makes a model answer
/// confidently from half the evidence.
pub fn fit_to_context(parts: &[String], context_tokens: u32, chars_per_token: f64) -> (String, bool) {
    let budget_tokens = (context_tokens as f64 * (1.0 - ANSWER_HEADROOM)).floor();
    let budget_chars = (budget_tokens * chars_per_token).floor() as usize;
    let mut out = String::new();
    let mut truncated = false;
    const MARKER: &str = "\n[truncated]";
    for p in parts {
        if out.len() + p.len() + 1 <= budget_chars {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(p);
            continue;
        }
        // Partial fit: keep what there is room for and SAY so.
        let room = budget_chars.saturating_sub(out.len() + MARKER.len());
        if room > 32 {
            if !out.is_empty() {
                out.push('\n');
            }
            let cut: String = p.chars().take(room).collect();
            out.push_str(&cut);
        }
        out.push_str(MARKER);
        truncated = true;
        break;
    }
    (out, truncated)
}

pub fn headroom_tokens(context_tokens: u32) -> u32 {
    (context_tokens as f64 * ANSWER_HEADROOM).floor() as u32
}

/// Behaviour 8: the 20 most common alert types have a deterministic
/// plain-language template, so Explain is correct with a weak model or with
/// no model at all (D-013). The model may only REPHRASE it.
pub const TEMPLATED_ALERTS: [&str; 20] = [
    "unusual_destination",
    "new_country_for_program",
    "unexpected_listener",
    "credential_in_argv",
    "suspicious_parent",
    "mass_file_read",
    "mass_file_delete",
    "crypto_miner_shape",
    "beaconing",
    "dns_tunneling",
    "privilege_escalation",
    "new_persistence",
    "package_from_unknown_source",
    "config_file_changed",
    "secret_file_read",
    "known_bad_destination",
    "port_scan",
    "unsigned_binary",
    "device_attached",
    "rootkit_indicator",
];

/// The match arms ARE the list: `TEMPLATED_ALERTS` exists for the UI and for
/// the test that asserts the two agree, and an action with no arm returns
/// None so the caller asks a model rather than printing a wrong sentence.
///
/// An earlier version guarded on `TEMPLATED_ALERTS.contains` first. That was
/// unreachable — anything not in the list already fell through to the
/// catch-all — and a mutation run proved it by disabling the guard with no
/// test failing.
pub fn template_for(alert_action: &str, entities: &Value) -> Option<String> {
    let who = entities["process"]["name"].as_str().unwrap_or("A program");
    let dest = entities["destination"]["ip"].as_str().unwrap_or("a destination");
    let country = entities["destination"]["geo"]["country"].as_str();
    let file = entities["file"]["path"].as_str().unwrap_or("a file");
    Some(match alert_action {
        "unusual_destination" => format!("{who} connected to {dest}, which it has not used before."),
        "new_country_for_program" => format!(
            "{who} connected to a server in {}, which it has not done before.",
            country.unwrap_or("a new country")
        ),
        "unexpected_listener" => format!("{who} started accepting connections from the network."),
        "credential_in_argv" => format!("{who} was started with what looks like a password or key in its command line."),
        "suspicious_parent" => format!("{who} was started by a program that does not normally start it."),
        "mass_file_read" => format!("{who} read an unusually large number of files."),
        "mass_file_delete" => format!("{who} deleted an unusually large number of files."),
        "crypto_miner_shape" => format!("{who} is using the machine in a pattern that looks like crypto mining."),
        "beaconing" => format!("{who} is contacting {dest} at regular intervals, which is how remote-control software behaves."),
        "dns_tunneling" => format!("{who} is sending unusual amounts of data inside DNS lookups."),
        "privilege_escalation" => format!("{who} gained more permissions than it started with."),
        "new_persistence" => format!("{who} arranged to start again automatically after a reboot."),
        "package_from_unknown_source" => format!("{who} installed software from a source this machine has not used before."),
        "config_file_changed" => format!("{file} was changed."),
        "secret_file_read" => format!("{who} read {file}, which usually holds credentials."),
        "known_bad_destination" => format!("{who} connected to {dest}, which is on a list of known-bad addresses."),
        "port_scan" => format!("{who} tried many ports in a short time, which is how scanning looks."),
        "unsigned_binary" => format!("{who} ran a program with no signature from a known publisher."),
        "device_attached" => "A new device was attached to this machine.".to_string(),
        "rootkit_indicator" => "Something on this machine is hiding itself from normal tools.".to_string(),
        _ => return None,
    })
}

/// Behaviour 9: a per-role eval score, and the threshold a role needs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalScore {
    pub model: String,
    pub role: String,
    /// 0.0 to 1.0.
    pub score: f64,
    pub tool_choice: f64,
    pub arg_validity: f64,
    pub envelope_validity: f64,
    pub plain_language: f64,
    pub latency_ms: u64,
}

/// The bar each role has to clear. Operator is highest because it proposes
/// changes to the machine; summarize is lowest because a clumsy summary is
/// annoying rather than dangerous.
pub fn role_threshold(role: &str) -> f64 {
    match role {
        "operator" => 0.80,
        "coding" => 0.75,
        "plan_review" => 0.75,
        "copilot" => 0.65,
        "explain" => 0.60,
        "label_suggest" => 0.60,
        "summarize" => 0.50,
        _ => 0.70,
    }
}

/// Behaviour 9: whether a model may hold a role, and why not in plain words.
pub fn may_hold_role(s: &EvalScore) -> Result<(), String> {
    let bar = role_threshold(&s.role);
    if s.score >= bar {
        return Ok(());
    }
    // Name the WEAKEST part, because "scored 0.4" tells the user nothing they
    // can act on and "its arguments were wrong half the time" tells them to
    // pick a bigger model.
    let parts = [
        ("it picked the wrong tool too often", s.tool_choice),
        ("its tool arguments were often invalid", s.arg_validity),
        ("it could not produce a valid answer structure", s.envelope_validity),
        ("its wording was not plain enough", s.plain_language),
    ];
    let worst = parts
        .iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(w, _)| *w)
        .unwrap_or("it scored too low");
    Err(format!(
        "{} is not used for {} because {} (scored {:.2}, needs {:.2}).",
        s.model, s.role, worst, s.score, bar
    ))
}

/// Behaviour 10: the permissions a strategy grants. Always the role's own —
/// the function exists so a test can assert that nothing varies, rather than
/// the invariant living only in a comment.
pub fn allowed_tools_for(
    role: crate::ai::router::Role,
    strategy: Strategy,
    all: &[Value],
) -> Vec<Value> {
    // `strategy` is deliberately unused for the decision. A weaker strategy
    // is a less capable assistant, never a more privileged one.
    let _ = strategy;
    crate::ai::runtime::tools_for_role(role, all)
}

/// Behaviour 10: every run records its strategy.
pub fn record_strategy(record: &mut Value, s: Strategy) {
    record["strategy"] = json!(s.as_str());
}
