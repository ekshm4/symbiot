//! What the `symbiot` CLI prints — `03-agent/13-cli-and-packaging/cli-output-design`.
//!
//! Pure functions over data, with no I/O. On a headless Pi or VPS the CLI is
//! the whole interface, so its output is a contract in the same sense the JSON
//! is, and a contract that can only be checked by running a binary and reading
//! its stdout does not get checked.
//!
//! Colour is decided ONCE, here, from `Style`. Scattering `isatty` checks
//! through the printing code is how a pipeline ends up with escape codes in
//! it: every new call site is a chance to forget.

use serde_json::Value;

/// Behaviour 1: the first line plus at most 14 more.
pub const MAX_STATUS_LINES: usize = 15;

/// Behaviour 3: colour only when stdout is a terminal and `NO_COLOR` is unset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    Plain,
    Colour,
}

impl Style {
    /// `NO_COLOR` wins over the TTY check: it is the user saying so, and
    /// honouring the terminal over an explicit request would be backwards.
    /// Any value counts, including empty — that is what the convention says.
    pub fn detect(is_tty: bool, no_color: Option<&str>) -> Style {
        if no_color.is_some() || !is_tty {
            Style::Plain
        } else {
            Style::Colour
        }
    }
}

/// Behaviour 3: `[ACT NOW]`, `[WATCH]`, `[FYI]`.
///
/// The bracketed text is ALWAYS present and colour is only ever added around
/// it. A label carried by colour alone is invisible to anyone piping the
/// output, reading a log, or colour-blind — so the text is the label and the
/// colour is decoration.
pub fn risk_label(level: &str, style: Style) -> String {
    let text = match level {
        "ACT NOW" | "act_now" | "critical" | "high" => "[ACT NOW]",
        "WATCH" | "watch" | "medium" => "[WATCH]",
        _ => "[FYI]",
    };
    match style {
        Style::Plain => text.to_string(),
        Style::Colour => {
            let code = match text {
                "[ACT NOW]" => "31;1", // red, bold
                "[WATCH]" => "33",     // yellow
                _ => "36",             // cyan
            };
            format!("\x1b[{code}m{text}\x1b[0m")
        }
    }
}

/// Behaviour 1's first line.
///
/// It states the machine's condition in a sentence before any number, because
/// the first thing someone needs over SSH is whether anything is wrong.
pub fn status_first_line(status: &Value) -> String {
    let alerts = status["alerts_open"].as_u64().unwrap_or(0);
    let capturing = status["capture"].as_str().unwrap_or("") == "capturing";
    let net = status["latency"]["net_ms"].as_f64().unwrap_or(0.0);
    let proc_us = status["latency"]["p50_us"]["net"].as_f64().unwrap_or(0.0);
    format!(
        "Symbiot is {} this machine. {alerts} alert{} need{} you. Capture {} · net {:.1} ms · proc {:.1} ms.",
        if capturing { "protecting" } else { "NOT protecting" },
        if alerts == 1 { "" } else { "s" },
        if alerts == 1 { "s" } else { "" },
        if capturing { "on" } else { "OFF" },
        net,
        proc_us / 1000.0,
    )
}

/// Behaviour 2: Agent integrity, within the first three lines.
///
/// Returns the line to print. `CHECK NOW` whenever a `self_tamper` alert is
/// open — the one thing the Agent must say loudly, because a tampered Agent
/// reporting "OK" is worse than one saying nothing.
pub fn integrity_line(open_alerts: &[Value]) -> String {
    let tamper = open_alerts.iter().find(|a| {
        a["detector"]["id"].as_str().unwrap_or("").contains("self_tamper")
            || a["rule"]["id"].as_str().unwrap_or("").contains("self_tamper")
    });
    match tamper {
        None => "Agent integrity: OK".to_string(),
        Some(a) => {
            let reason = a["summary"]["what"]
                .as_str()
                .or_else(|| a["message"].as_str())
                .unwrap_or("integrity check failed");
            format!("Agent integrity: CHECK NOW — {reason}")
        }
    }
}

/// Behaviour 4: `alerts show` — three labelled lines, then the technical block.
///
/// The plain lines come first and always, because someone who cannot read a
/// rule id still has to decide what to do. The technical block hides nothing
/// (P7): it is below, not instead.
pub fn alert_show(alert: &Value, style: Style) -> Vec<String> {
    let s = |p: &str| alert["summary"][p].as_str().unwrap_or("—").to_string();
    let mut out = vec![
        format!(
            "{} {}",
            risk_label(alert["risk"].as_str().unwrap_or("FYI"), style),
            alert["title"].as_str().unwrap_or("Alert")
        ),
        format!("What happened: {}", s("what")),
        format!("Why it matters: {}", s("why")),
        format!("What to do:     {}", s("todo")),
        String::new(),
        "Technical details".to_string(),
    ];
    let rule = alert["rule"]["id"]
        .as_str()
        .or_else(|| alert["detector"]["id"].as_str())
        .unwrap_or("—");
    out.push(format!("  rule id:   {rule}"));
    let mitre = alert["mitre"]["technique"]
        .as_str()
        .or_else(|| alert["threat"]["technique"]["id"].as_str())
        .unwrap_or("—");
    out.push(format!("  MITRE:     {mitre}"));
    if let Some(fields) = alert["key_fields"].as_object() {
        for (k, v) in fields {
            out.push(format!("  {k}: {}", render_cell(v)));
        }
    }
    out
}

/// The same cell renderer the tables use, exposed so `plancli` does not grow
/// a second one that formats a value differently in the confirm prompt than
/// in the table above it.
pub fn render_cell_pub(v: &Value) -> String {
    render_cell(v)
}

fn render_cell(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Behaviour 5: a table that fits the terminal.
///
/// Truncates with `…` and never wraps inside a column: a wrapped cell breaks
/// the alignment of every row below it, which is what makes a table readable
/// at a glance in the first place. `wide` turns truncation off rather than
/// widening the terminal.
pub fn table(headers: &[&str], rows: &[Vec<String>], width: usize, wide: bool) -> Vec<String> {
    let cols = headers.len();
    let mut w: Vec<usize> = headers.iter().map(|h| h.chars().count()).collect();
    for r in rows {
        for (i, c) in r.iter().take(cols).enumerate() {
            w[i] = w[i].max(c.chars().count());
        }
    }

    if !wide {
        // Two spaces between columns.
        let gaps = 2 * (cols.saturating_sub(1));
        let mut total: usize = w.iter().sum::<usize>() + gaps;
        // Shrink the WIDEST column until it fits, so one long path does not
        // squeeze every other column into uselessness.
        while total > width {
            let (i, &widest) = w
                .iter()
                .enumerate()
                .max_by_key(|(_, v)| **v)
                .expect("at least one column");
            // 2 is the floor: one character plus the ellipsis.
            if widest <= 2 {
                break;
            }
            w[i] = widest - 1;
            total -= 1;
        }
    }

    let fmt = |cells: &[String]| -> String {
        let mut parts = Vec::with_capacity(cols);
        for i in 0..cols {
            let raw = cells.get(i).cloned().unwrap_or_default();
            let cell = if !wide && raw.chars().count() > w[i] {
                let keep = w[i].saturating_sub(1);
                let mut t: String = raw.chars().take(keep).collect();
                t.push('…');
                t
            } else {
                raw
            };
            let pad = w[i].saturating_sub(cell.chars().count());
            parts.push(format!("{cell}{}", " ".repeat(pad)));
        }
        parts.join("  ").trim_end().to_string()
    };

    let mut out = vec![fmt(&headers.iter().map(|h| h.to_string()).collect::<Vec<_>>())];
    for r in rows {
        out.push(fmt(r));
    }
    out
}

/// Behaviour 6: every error gets a sentence, its code, and a `Try:` line.
///
/// The hint is the point. "NOT_AUTHENTICATED" tells a non-coder nothing; the
/// command that fixes it tells them everything. Every code the tool API can
/// return is covered, and `hint_for` returns a usable line for an unknown code
/// too — a new code added on the Agent side must not produce an error with no
/// way forward.
pub fn error_block(code: &str, message: &str) -> Vec<String> {
    vec![
        message.trim_end_matches('.').to_string() + ".",
        format!("Error code: {code}"),
        format!("Try: {}", hint_for(code)),
    ]
}

pub fn hint_for(code: &str) -> &'static str {
    match code {
        "NOT_AUTHENTICATED" => "sudo usermod -aG symbiot $USER, then log out and back in",
        "DENIED_BY_ACTOR" => "run this as yourself rather than through an automation",
        "RATE_LIMITED" => "wait a moment and run it again; something is holding many connections",
        "INVALID_ARGS" => "symbiot --help, and check the argument it named",
        "NOT_FOUND" => "symbiot status, to see what this Agent supports",
        "PROTOCOL_VERSION" => "update both symbiot and symbiotd to the same version",
        "INTERNAL" => "journalctl -u symbiotd -n 50, and report what it says",
        "NO_AGENT" => "sudo systemctl start symbiotd",
        // Distinct from every named code on purpose. It used to repeat
        // INTERNAL's hint, which meant a code whose arm was deleted fell
        // through and still looked handled — a test could not tell the
        // difference. Saying the code is unrecognised is also the honest
        // thing: the CLI does not know what this is.
        _ => "symbiot --version on both sides; this CLI does not recognise that error code",
    }
}

/// Behaviour 7: a plan prints its steps and does NOT run.
///
/// The confirm command is the last line, so it is the thing left on screen.
/// `DESTRUCTIVE` is a tag on the step rather than a colour, for the same
/// reason risk labels are text.
pub fn plan_block(plan: &Value) -> Vec<String> {
    let id = plan["id"].as_str().unwrap_or("—");
    let mut out = vec![format!(
        "Plan {id}: {}",
        plan["title"].as_str().unwrap_or("proposed changes")
    )];
    let steps = plan["steps"].as_array().cloned().unwrap_or_default();
    for (i, s) in steps.iter().enumerate() {
        let destructive = s["destructive"].as_bool().unwrap_or(false)
            || s["reversible"].as_bool() == Some(false);
        out.push(format!(
            "  {}. {}{}",
            i + 1,
            s["describe"]
                .as_str()
                .or_else(|| s["tool"].as_str())
                .unwrap_or("step"),
            if destructive { "   DESTRUCTIVE" } else { "" }
        ));
    }
    out.push(String::new());
    out.push(format!("Nothing has run. Confirm with: symbiot plans confirm {id}"));
    out
}

/// Behaviour 8: `--json` is the contract and nothing else.
///
/// Checked rather than trusted: a single `println!` of a decorated string into
/// the JSON path makes the output unparseable for the script that depends on
/// it, and that breaks at the call site rather than here.
pub fn json_is_clean(text: &str) -> bool {
    !text.contains('\x1b') && serde_json::from_str::<Value>(text).is_ok()
}
