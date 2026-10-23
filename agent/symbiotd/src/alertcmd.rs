//! `symbiot alerts` — `03-agent/13-cli-and-packaging/commands` behaviour 3.
//!
//! `list | show <id> | ack <id> | resolve <id> | false-positive <id>`.
//!
//! The subcommands that CHANGE an alert are the interesting part. An alert's
//! state is what a user relies on to know what still needs attention, so a
//! transition that silently does nothing — or one that quietly reopens
//! something already dealt with — is worse than an error.

use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Open,
    Acknowledged,
    Resolved,
    FalsePositive,
    /// Set by rule suppression, which a human created. Not reachable from the
    /// CLI, which is why there is no `Action` for it.
    Suppressed,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Open => "open",
            State::Acknowledged => "acknowledged",
            State::Resolved => "resolved",
            State::FalsePositive => "false_positive",
            State::Suppressed => "suppressed",
        }
    }

    pub fn parse(s: &str) -> Option<State> {
        Some(match s {
            "open" => State::Open,
            "acknowledged" => State::Acknowledged,
            "resolved" => State::Resolved,
            "false_positive" => State::FalsePositive,
            "suppressed" => State::Suppressed,
            _ => return None,
        })
    }

    /// Whether this state still wants the user's attention, which is what the
    /// `list` default filters on.
    pub fn is_open(self) -> bool {
        matches!(self, State::Open | State::Acknowledged)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Ack,
    Resolve,
    FalsePositive,
}

impl Action {
    pub fn parse(s: &str) -> Option<Action> {
        Some(match s {
            "ack" => Action::Ack,
            "resolve" => Action::Resolve,
            // Both spellings, because the CLI word has a hyphen and the
            // stored value has an underscore.
            "false-positive" | "false_positive" => Action::FalsePositive,
            _ => return None,
        })
    }

    pub fn target(self) -> State {
        match self {
            Action::Ack => State::Acknowledged,
            Action::Resolve => State::Resolved,
            Action::FalsePositive => State::FalsePositive,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CmdError {
    NotFound(String),
    /// The transition is not allowed from the current state.
    Refused { from: State, to: State, why: String },
    UnknownSubcommand(String),
    MissingId(&'static str),
    /// `alert-schema.md` §2.4: "any → `false_positive` (**human only**)".
    ///
    /// The rule was written down and never enforced. `apply`'s only caller
    /// was the CLI, which hardcodes `human:cli`, so it was true by accident —
    /// and the moment a second caller arrived (the socket) an AI could mark a
    /// finding wrong. Marking a false positive is the one status change that
    /// writes a training label, so an AI doing it would be a model teaching
    /// itself that its own output was noise.
    NotHuman { actor: String },
}

impl CmdError {
    pub fn code(&self) -> &'static str {
        match self {
            CmdError::NotFound(_) => "NOT_FOUND",
            CmdError::Refused { .. } => "INVALID_STATE",
            CmdError::UnknownSubcommand(_) => "INVALID_ARGS",
            CmdError::MissingId(_) => "INVALID_ARGS",
            CmdError::NotHuman { .. } => "DENIED_BY_ACTOR",
        }
    }

    /// Behaviour 8: a non-zero exit, named by its code.
    pub fn exit_code(&self) -> i32 {
        match self {
            CmdError::NotFound(_) => 4,
            CmdError::Refused { .. } => 5,
            CmdError::UnknownSubcommand(_) | CmdError::MissingId(_) => 2,
            CmdError::NotHuman { .. } => 5,
        }
    }
}

impl std::fmt::Display for CmdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CmdError::NotFound(id) => write!(f, "no alert {id}"),
            CmdError::Refused { from, to, why } => write!(
                f,
                "cannot mark a {} alert as {}: {why}",
                from.as_str(),
                to.as_str()
            ),
            CmdError::UnknownSubcommand(s) => write!(
                f,
                "unknown subcommand \"{s}\"; expected list, show, ack, resolve or false-positive"
            ),
            CmdError::MissingId(sub) => write!(f, "{sub} needs an alert id"),
            CmdError::NotHuman { actor } => write!(
                f,
                "only a human may mark an alert a false positive, not {actor}"
            ),
        }
    }
}

/// Which transitions are allowed.
///
/// Resolved and false-positive are both TERMINAL. Letting `ack` reopen a
/// resolved alert would mean a user who has dealt with something sees it come
/// back in the open list, which is the one outcome that makes the list
/// untrustworthy.
pub fn may_transition(from: State, to: State) -> Result<(), String> {
    // `alert-schema.md` §2.4: `open -> acknowledged -> resolved`; any ->
    // `false_positive` (human only); any -> `suppressed` (by rule).
    //
    // "any -> false_positive" is deliberate and worth stating: a user who
    // resolved something and THEN realised it was never real must still be
    // able to say so, because that is what writes the training label.
    match (from, to) {
        _ if from == to => Err(format!("it is already {}", to.as_str())),
        (_, State::FalsePositive) => Ok(()),
        (State::Open, State::Acknowledged | State::Resolved) => Ok(()),
        (State::Acknowledged, State::Resolved) => Ok(()),
        (State::Resolved | State::FalsePositive | State::Suppressed, _) => {
            Err("it is already closed; only marking it a false positive is still allowed".into())
        }
        (_, State::Open) => Err("an alert cannot be reopened here".into()),
        (_, State::Suppressed) => {
            Err("suppression comes from a rule, not from this command".into())
        }
        _ => Err("that is not a transition".into()),
    }
}

/// Apply a subcommand to one alert. Returns the updated alert, so the caller
/// prints the new state rather than assuming it.
pub fn apply(alert: &Value, action: Action, actor: &str, now: &str) -> Result<Value, CmdError> {
    let from = alert["alert"]["status"]
        .as_str()
        .and_then(State::parse)
        .unwrap_or(State::Open);
    let to = action.target();
    // Before the transition check, so the refusal names the real reason: a
    // copilot trying to false-positive a resolved alert is refused for being
    // a copilot, not for the alert's state.
    if to == State::FalsePositive {
        // The KIND, before the colon. Matching the whole string refused every
        // identified human — the same bug `profiles::human_only` and
        // `toolapi::LOCAL_ACTORS` each had.
        let kind = actor.split(':').next().unwrap_or(actor);
        if !matches!(kind, "human" | "remote_human") {
            return Err(CmdError::NotHuman { actor: actor.to_string() });
        }
    }
    may_transition(from, to).map_err(|why| CmdError::Refused { from, to, why })?;

    let mut out = alert.clone();
    out["alert"]["status"] = json!(to.as_str());
    // The history is appended, never replaced: "who closed this and when" is
    // the question asked after the fact, and the previous state is part of
    // the answer.
    let mut history = out["alert"]["history"].as_array().cloned().unwrap_or_default();
    history.push(json!({"at": now, "actor": actor,
                        "from": from.as_str(), "to": to.as_str()}));
    out["alert"]["history"] = Value::Array(history);
    out["alert"]["updated"] = json!(now);
    out["resolution"] = json!({"by": actor, "at": now});

    // `alert-schema.md` §2.5: marking a false positive also writes the
    // training label `normal` on the primary event, but ONLY when ML produced
    // the alert. Labelling a rule's output would teach the model from data it
    // never scored.
    if to == State::FalsePositive && out["detector"]["type"] == "ml" {
        out["evidence"]["primary"]["symbiot"]["labels"]["training"] = json!("normal");
    }
    Ok(out)
}

/// `alerts list` — one line each, newest first.
///
/// Open alerts only by default: a list that includes everything ever resolved
/// is a list nobody reads.
pub fn list_lines(alerts: &[Value], all: bool, width: usize) -> Vec<String> {
    let mut rows: Vec<&Value> = alerts
        .iter()
        .filter(|a| {
            all || a["alert"]["status"]
                .as_str()
                .and_then(State::parse)
                .unwrap_or(State::Open)
                .is_open()
        })
        .collect();
    // Newest first, by `alert.updated` and then `alert.created`. Sorting on a
    // field the contract does not define would leave the order as whatever
    // the store happened to return, which looks sorted until it is not.
    let when = |a: &Value| {
        a["alert"]["updated"]
            .as_str()
            .or_else(|| a["alert"]["created"].as_str())
            .unwrap_or("")
            .to_string()
    };
    rows.sort_by(|a, b| when(b).cmp(&when(a)).then_with(|| {
        // A stable tie-break, so two alerts in the same second do not swap
        // between runs.
        a["alert"]["id"].as_str().unwrap_or("").cmp(b["alert"]["id"].as_str().unwrap_or(""))
    }));
    if rows.is_empty() {
        return vec![if all {
            "No alerts.".to_string()
        } else {
            "Nothing needs your attention.".to_string()
        }];
    }
    rows.iter()
        .map(|a| {
            let id = a["alert"]["id"].as_str().unwrap_or("?");
            let risk = a["alert"]["risk_label"].as_str().unwrap_or("unknown");
            let state = a["alert"]["status"].as_str().unwrap_or("open");
            let what = a["summary"]["what"].as_str().unwrap_or("");
            let head = format!("{id}  {risk:<8} {state:<13} ");
            let room = width.saturating_sub(head.chars().count());
            let mut what: String = what.chars().take(room).collect();
            if what.chars().count() < a["summary"]["what"].as_str().unwrap_or("").chars().count()
                && room > 1
            {
                what.pop();
                what.push('…');
            }
            format!("{head}{what}")
        })
        .collect()
}

/// Dispatch one `symbiot alerts ...` invocation. Returns the lines to print.
pub fn dispatch(
    args: &[&str],
    alerts: &[Value],
    style: crate::cliout::Style,
    width: usize,
) -> Result<Vec<String>, CmdError> {
    let sub = args.first().copied().unwrap_or("list");
    match sub {
        "list" => Ok(list_lines(alerts, args.contains(&"--all"), width)),
        "show" => {
            let id = args.get(1).copied().ok_or(CmdError::MissingId("show"))?;
            let a = find(alerts, id)?;
            Ok(crate::cliout::alert_show(a, style))
        }
        "ack" | "resolve" | "false-positive" | "false_positive" => {
            let id = args.get(1).copied().ok_or(CmdError::MissingId("that subcommand"))?;
            let a = find(alerts, id)?;
            let action = Action::parse(sub).expect("the arm matched");
            let updated = apply(a, action, "human:cli", "now")?;
            Ok(vec![format!(
                "{id} is now {}.",
                updated["alert"]["status"].as_str().unwrap_or("?")
            )])
        }
        other => Err(CmdError::UnknownSubcommand(other.to_string())),
    }
}

fn find<'a>(alerts: &'a [Value], id: &str) -> Result<&'a Value, CmdError> {
    alerts
        .iter()
        .find(|a| a["alert"]["id"].as_str() == Some(id))
        .ok_or_else(|| CmdError::NotFound(id.to_string()))
}
