//! `symbiot plans | confirm | cancel | undo` —
//! `03-agent/13-cli-and-packaging/headless-confirmations`.
//!
//! Confirming from a terminal is the path a server operator actually uses, so
//! it has to be as careful as the App's dialog. Two rules carry the weight:
//! the default answer is No, and there is no flag that confirms destructive
//! steps in bulk — not as an oversight, but because a scripted
//! `--yes-to-everything` is how a careful confirm step becomes a formality.

use serde_json::Value;

use crate::plan::{Effect, Plan, PlanError, StepState};

/// Behaviour 4: the channel every CLI confirmation is sent with.
pub const CHANNEL: &str = "cli";
/// And the actor. Not configurable: the CLI can only be a human, because the
/// socket it needs is unreachable from an AI sandbox.
pub const ACTOR: &str = "human";

/// Behaviour 1: `symbiot plans`.
///
/// Open plans only. A list including everything ever finished is a list
/// nobody reads, and the question this command answers is "what is waiting
/// for me".
pub fn plans_lines(plans: &[Plan], width: usize) -> Vec<String> {
    let open: Vec<&Plan> = plans.iter().filter(|p| !p.state.is_terminal()).collect();
    if open.is_empty() {
        return vec!["No plans are waiting.".to_string()];
    }
    open.iter()
        .map(|p| {
            let next = p
                .steps
                .iter()
                .find(|s| s.state == StepState::AwaitingConfirm)
                .map(|s| format!("step {} ({})", s.id, s.tool))
                .unwrap_or_else(|| "nothing waiting".to_string());
            // The requester includes the MODEL for an AI plan: "the operator
            // proposed this" is not enough to judge it by.
            let who = match &p.model {
                Some(m) => format!("{} via {m}", p.requester),
                None => p.requester.clone(),
            };
            let line = format!("{}  {}  {}  next: {next}", p.id, p.state.as_str(), who);
            if line.chars().count() > width && width > 1 {
                let mut t: String = line.chars().take(width - 1).collect();
                t.push('…');
                t
            } else {
                line
            }
        })
        .collect()
}

/// Behaviour 2: what the prompt shows for one step, and the question.
pub fn step_prompt(plan: &Plan, step_id: &str) -> Option<Vec<String>> {
    let (n, s) = plan
        .steps
        .iter()
        .enumerate()
        .find(|(_, s)| s.id == step_id)?;
    let mut out = vec![
        // The plain description first, then the exact command. An operator
        // confirming from a terminal needs both: one to decide, one to check.
        format!("Step {} of {}: {}", n + 1, plan.steps.len(), describe(s)),
        format!("  command:     {} {}", s.tool, compact_args(&s.args)),
        format!("  destructive: {}", if s.effect == Effect::Destructive { "YES" } else { "no" }),
        format!(
            "  can undo:    {}",
            if s.reversible { "yes" } else { "NO" }
        ),
    ];
    // Behaviour 2's question, with the default spelled out. `[y/N]` with the
    // capital on N is the convention that says which way Enter goes.
    out.push(format!("Confirm step {}? [y/N]", n + 1));
    Some(out)
}

fn describe(s: &crate::plan::Step) -> String {
    match s.tool.as_str() {
        "network.block_ip" => format!(
            "block {}",
            s.args["ip"].as_str().unwrap_or("an address")
        ),
        "network.unblock_ip" => format!(
            "unblock {}",
            s.args["ip"].as_str().unwrap_or("an address")
        ),
        "file.delete" => format!("delete {}", s.args["path"].as_str().unwrap_or("a file")),
        "process.kill" => format!(
            "stop process {}",
            s.args["pid"].as_u64().map(|p| p.to_string()).unwrap_or_else(|| "?".into())
        ),
        "config.set" => "change a setting".to_string(),
        "service.restart" => "restart a service".to_string(),
        // An unknown tool is named rather than described, which is honest:
        // inventing a description for a tool this code does not know would
        // be worse than showing the name.
        other => format!("run {other}"),
    }
}

fn compact_args(args: &Value) -> String {
    match args.as_object() {
        Some(o) if o.is_empty() => String::new(),
        Some(o) => o
            .iter()
            .map(|(k, v)| format!("{k}={}", crate::cliout::render_cell_pub(v)))
            .collect::<Vec<_>>()
            .join(" "),
        None => args.to_string(),
    }
}

/// Behaviour 3: how a non-interactive invocation may confirm.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfirmArgs {
    /// `--step <id>`, one at a time.
    Step(String),
    /// `--all-non-destructive`.
    AllNonDestructive,
    /// No flags: walk the steps interactively.
    Interactive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliError {
    /// Behaviour 3: a flag that would confirm destructive steps in bulk.
    NoBulkDestructive(String),
    /// Behaviour 3: non-interactive with neither flag.
    NeedsStepOrFlag,
    /// Behaviour 4.
    NoSocket,
    Plan(PlanError),
    NoSuchPlan(String),
}

impl CliError {
    pub fn code(&self) -> &'static str {
        match self {
            CliError::NoBulkDestructive(_) | CliError::NeedsStepOrFlag => "INVALID_ARGS",
            CliError::NoSocket => "NOT_AUTHENTICATED",
            CliError::NoSuchPlan(_) => "NOT_FOUND",
            CliError::Plan(p) => p.code(),
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::NoSocket => 3,
            CliError::NoSuchPlan(_) => 4,
            _ => 2,
        }
    }
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliError::NoBulkDestructive(flag) => write!(
                f,
                "there is no {flag}: a destructive step is confirmed one at a time with \
                 --step <id>. Confirming destructive steps in bulk is the thing this \
                 command exists to prevent."
            ),
            CliError::NeedsStepOrFlag => write!(
                f,
                "this is not a terminal, so there is nothing to answer a prompt. \
                 Use --step <id> for each step, or --all-non-destructive."
            ),
            CliError::NoSocket => write!(
                f,
                "cannot reach the Agent's socket. Is symbiotd running? Try: \
                 sudo systemctl start symbiotd"
            ),
            CliError::NoSuchPlan(id) => write!(f, "no plan {id}"),
            CliError::Plan(p) => write!(f, "{p}"),
        }
    }
}

/// Behaviour 3: the flags a scripted confirmation may use.
///
/// Any flag that smells like "confirm everything" is refused BY NAME, so an
/// operator who tries one is told why rather than left to find that it does
/// not exist.
pub fn parse_confirm_args(argv: &[&str], interactive: bool) -> Result<ConfirmArgs, CliError> {
    for bad in ["--all", "--yes", "-y", "--force", "--all-steps", "--confirm-all",
                "--non-interactive"] {
        if argv.contains(&bad) {
            return Err(CliError::NoBulkDestructive(bad.to_string()));
        }
    }
    // Both together is contradictory, and the old order silently preferred
    // the bulk flag — which confirms MORE than `--step` alone, so the
    // ambiguity resolved in the unsafe direction. Refuse instead.
    let has_bulk = argv.contains(&"--all-non-destructive");
    let step_at = argv.iter().position(|a| *a == "--step");
    if has_bulk && step_at.is_some() {
        return Err(CliError::NeedsStepOrFlag);
    }
    if has_bulk {
        return Ok(ConfirmArgs::AllNonDestructive);
    }
    if let Some(i) = step_at {
        return match argv.get(i + 1) {
            Some(id) if !id.starts_with("--") => Ok(ConfirmArgs::Step(id.to_string())),
            _ => Err(CliError::NeedsStepOrFlag),
        };
    }
    if interactive {
        Ok(ConfirmArgs::Interactive)
    } else {
        // Behaviour 3: no prompt is possible, so a flag is required. Silently
        // confirming would be exactly the bulk confirmation this forbids.
        Err(CliError::NeedsStepOrFlag)
    }
}

/// Behaviour 4: the CLI always sends actor `human` and channel `cli`.
pub fn confirm_envelope(plan_id: &str, step: Option<&str>, all_nd: bool) -> Value {
    serde_json::json!({
        "plan": plan_id,
        "step": step,
        "all_remaining_non_destructive": all_nd,
        "actor": ACTOR,
        "channel": CHANNEL,
    })
}

/// Behaviour 4's refusal: the coding agent's sandbox has no socket, so
/// running the CLI from it fails at the connection rather than being
/// detected and refused — which is the stronger guarantee, because it does
/// not depend on anyone remembering to check.
pub fn connect_check(socket_reachable: bool) -> Result<(), CliError> {
    if socket_reachable {
        Ok(())
    } else {
        Err(CliError::NoSocket)
    }
}

/// Run one non-interactive confirmation against a plan.
pub fn apply_confirm(plan: &mut Plan, args: &ConfirmArgs) -> Result<Vec<String>, CliError> {
    match args {
        ConfirmArgs::Step(id) => {
            plan.confirm(ACTOR, Some(id), false).map_err(CliError::Plan)
        }
        ConfirmArgs::AllNonDestructive => {
            plan.confirm(ACTOR, None, true).map_err(CliError::Plan)
        }
        ConfirmArgs::Interactive => {
            plan.confirm(ACTOR, None, false).map_err(CliError::Plan)
        }
    }
}

/// Behaviour 5: `symbiot cancel <plan>`.
pub fn cancel(plans: &mut [Plan], id: &str) -> Result<String, CliError> {
    let p = plans
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| CliError::NoSuchPlan(id.to_string()))?;
    p.cancel();
    Ok(format!("{id} is cancelled."))
}
