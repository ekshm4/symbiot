//! Copilot — `02-backend/02-ai-engine/copilot`.
//!
//! The AI that DRAFTS. Every output here is a proposal a human has to accept:
//! a rule as YAML, a policy, label suggestions, a canvas command, a plan
//! draft. Nothing it produces is enabled, written or run by producing it.
//!
//! Behaviour 6 is the one that holds the rest up: Copilot never calls a write
//! tool other than the `operator-permissions.md` §6 suggestion allowlist. That
//! is enforced in `runtime::tools_for_role` by not OFFERING them, and checked
//! again here, because a draft that quietly took effect would break P3 in the
//! least visible way possible.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::runtime::SUGGESTION_TOOLS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftKind {
    Rule,
    Policy,
    Labels,
    Command,
    Plan,
}

impl DraftKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DraftKind::Rule => "rule",
            DraftKind::Policy => "policy",
            DraftKind::Labels => "labels",
            DraftKind::Command => "command",
            DraftKind::Plan => "plan",
        }
    }

    pub fn parse(s: &str) -> Option<DraftKind> {
        Some(match s {
            "rule" => DraftKind::Rule,
            "policy" => DraftKind::Policy,
            "labels" => DraftKind::Labels,
            "command" => DraftKind::Command,
            "plan" => DraftKind::Plan,
            _ => return None,
        })
    }

    /// The read tool that VALIDATES this kind of draft. Each kind is checked
    /// by the system that owns it rather than by Copilot's own opinion of
    /// whether the YAML it wrote is valid.
    pub fn validator(self) -> Option<&'static str> {
        match self {
            DraftKind::Rule => Some("rules.validate"),
            DraftKind::Policy => Some("privacy.preview_policy"),
            DraftKind::Labels => Some("ml.suggest_labels"),
            // A command and a plan are reviewed by the human in the card and
            // the Plan View; there is no tool that can say whether a command
            // is the one the user wanted.
            DraftKind::Command | DraftKind::Plan => None,
        }
    }
}

/// A Copilot output. `accepted` is never set here — only a human sets it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    pub kind: DraftKind,
    /// The drafted artefact: YAML for a rule, a policy object, a command
    /// string, a plan.
    pub body: Value,
    /// Why, in plain language, for the card. A draft a user cannot judge is a
    /// draft they will accept without reading.
    pub reason: String,
    /// What validated it, and what it said.
    pub validated_by: Option<String>,
    pub validation_error: Option<String>,
    /// Behaviour 1: one retry, then show the error.
    pub attempts: u32,
    /// Always "draft". There is no constructor that produces anything else.
    pub state: String,
}

impl Draft {
    pub fn is_valid(&self) -> bool {
        self.validation_error.is_none()
    }
}

/// Behaviour 6: the check, as a function, so it can be asserted rather than
/// assumed.
pub fn copilot_may_call(tool_name: &str, effect: &str) -> bool {
    effect == "read" || SUGGESTION_TOOLS.contains(&tool_name)
}

/// A validator, injected so the draft loop is testable without the Agent.
pub trait Validator {
    /// Ok(()) or the error to show.
    fn validate(&mut self, tool: &str, body: &Value) -> Result<(), String>;
}

/// Behaviours 1–5: produce a draft, validating it where a validator exists.
///
/// `generate` is called once, and once more if the first attempt fails
/// validation. One retry, not a loop: a model that produced invalid YAML
/// twice will usually produce it a third time, and spending the user's
/// tokens discovering that is worse than showing them the error.
pub fn draft(
    kind: DraftKind,
    mut generate: impl FnMut(u32) -> (Value, String),
    validator: &mut dyn Validator,
) -> Draft {
    let mut attempts = 0;
    let mut last: Option<Draft> = None;

    loop {
        attempts += 1;
        let (body, reason) = generate(attempts);
        let mut d = Draft {
            kind,
            body,
            reason,
            validated_by: kind.validator().map(str::to_owned),
            validation_error: None,
            attempts,
            state: "draft".to_string(),
        };
        match kind.validator() {
            None => return d,
            Some(tool) => match validator.validate(tool, &d.body) {
                Ok(()) => return d,
                Err(e) => {
                    d.validation_error = Some(e);
                    last = Some(d);
                }
            },
        }
        if attempts >= 2 {
            // Behaviour 1: shown WITH the error, not swallowed and not
            // retried forever.
            return last.expect("set on the failing branch");
        }
    }
}

/// Behaviour 4: the canvas card's command and its reason.
pub fn command_draft(component: &str, command: &str, reason: &str) -> Draft {
    Draft {
        kind: DraftKind::Command,
        body: json!({"component": component, "command": command}),
        reason: reason.to_string(),
        validated_by: None,
        validation_error: None,
        attempts: 1,
        state: "draft".to_string(),
    }
}
