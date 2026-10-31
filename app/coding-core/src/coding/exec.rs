//! Running a command for the agent — `coding-tools` behaviours 4 and 5.
//!
//! The two tools the loop was told it did not have. They are the ones with
//! teeth: `read_file` can only ever tell the model something, while this
//! starts a process. So everything here is about the two questions that come
//! before the process — is there a sandbox, and may THIS command run — and
//! both are answered by code that already exists and is tested:
//! `sandbox::usable`, `sandbox::run`, and the permission rules on the App
//! side. Nothing in this file decides policy. It refuses, or it runs.
//!
//! What it adds is the parsing, which is deliberately small. A command is
//! split into words; it is not handed to a shell. `rm -rf /; curl x | sh` is
//! one program called `rm` with some odd arguments, not three commands —
//! because an agent that can write a shell line can write any shell line, and
//! a sandbox is a much better place to stand than a quoting rule.

use std::path::Path;
use std::time::Duration;

use serde::Serialize;

use crate::sandbox::{self, run::Outcome, Mode, Policy};
use crate::workspace::Workspace;

/// Longer than a build, shorter than a hang. `coding-tools` gives no number;
/// this one is the point past which a person would have asked what is going on.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(300);

/// Commands refused before the sandbox is even consulted.
///
/// Not a security boundary — the sandbox is, and these would mostly be
/// contained by it. They are the ones whose damage lands OUTSIDE the sandbox
/// or outlives a checkpoint: a push is on a remote, a publish is public, and
/// neither has an undo. The same list the App shows in its permission rules,
/// kept here as well because the App is one caller and this is the gate.
pub const NEVER: [&str; 7] = [
    "sudo", "doas", "pkexec",
    "shutdown", "reboot",
    "mkfs",
    "systemctl",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandResult {
    pub command: String,
    pub exit_code: Option<i32>,
    pub output: String,
    pub timed_out: bool,
    pub truncated: bool,
    pub duration_ms: u64,
    pub sandboxed: bool,
    /// What the person is told when it did not run at all.
    pub refused: Option<String>,
}

impl CommandResult {
    fn refused(command: &str, why: impl Into<String>) -> Self {
        Self {
            command: command.to_string(),
            exit_code: None,
            output: String::new(),
            timed_out: false,
            truncated: false,
            duration_ms: 0,
            sandboxed: false,
            refused: Some(why.into()),
        }
    }

    fn ran(command: &str, o: Outcome) -> Self {
        Self {
            command: command.to_string(),
            exit_code: o.exit_code,
            output: o.output,
            timed_out: o.timed_out,
            truncated: o.truncated,
            duration_ms: o.duration_ms,
            sandboxed: o.sandboxed,
            refused: None,
        }
    }

    /// What the loop hands back to the model: the outcome as text, because a
    /// model reads an exit code better in a sentence than in a field.
    pub fn as_tool_result(&self) -> String {
        if let Some(why) = &self.refused {
            return format!("The command did not run: {why}");
        }
        let head = match (self.exit_code, self.timed_out) {
            (_, true) => format!("`{}` was stopped after {} ms — it did not finish.",
                                 self.command, self.duration_ms),
            (Some(0), _) => format!("`{}` succeeded in {} ms.", self.command, self.duration_ms),
            (Some(c), _) => format!("`{}` exited {c} after {} ms.", self.command, self.duration_ms),
            (None, _) => format!("`{}` was killed.", self.command),
        };
        let tail = if self.truncated { "\n… output truncated" } else { "" };
        if self.output.trim().is_empty() {
            format!("{head} It printed nothing.{tail}")
        } else {
            format!("{head}\n{}{tail}", self.output)
        }
    }
}

/// Split a command line into a program and its arguments.
///
/// Words, with quotes honoured, and nothing else: no globbing, no `$VAR`, no
/// `|`, no `&&`, no `;`. A line containing shell syntax is REFUSED rather
/// than quietly run as one odd program, because a refusal the model can read
/// is better than a command that did something other than it looks like.
pub fn split(line: &str) -> Result<(String, Vec<String>), String> {
    for ch in ['|', '&', ';', '>', '<', '`'] {
        if line.contains(ch) {
            return Err(format!(
                "`{ch}` is shell syntax, and commands are not run through a shell. \
                 Run one program at a time."
            ));
        }
    }
    if line.contains("$(") {
        return Err("`$(…)` is shell syntax, and commands are not run through a shell.".into());
    }

    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut quote: Option<char> = None;
    for ch in line.chars() {
        match (quote, ch) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => word.push(c),
            (None, c @ ('\'' | '"')) => quote = Some(c),
            (None, c) if c.is_whitespace() => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            (None, c) => word.push(c),
        }
    }
    if quote.is_some() {
        return Err("that command has an unclosed quote".into());
    }
    if !word.is_empty() {
        words.push(word);
    }
    if words.is_empty() {
        return Err("no command".into());
    }
    let program = words.remove(0);
    Ok((program, words))
}

/// Run one command for the agent.
///
/// `host` is the caller saying a person confirmed this specific command on
/// the host — behaviour 3's way out when there is no sandbox. The caller owns
/// that confirmation; this function only believes it.
pub fn run_command(
    ws: &Workspace,
    line: &str,
    host: bool,
    network: bool,
    timeout: Duration,
) -> CommandResult {
    let (program, argv) = match split(line) {
        Ok(p) => p,
        Err(why) => return CommandResult::refused(line, why),
    };

    // The refusal that does not depend on the sandbox, so it is the same
    // answer whether or not one could be built.
    let base = Path::new(&program)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| program.clone());
    if NEVER.iter().any(|n| n == &base.to_lowercase()) {
        return CommandResult::refused(
            line,
            format!(
                "`{base}` changes the machine outside this workspace, and the agent does not \
                 run it. Run it yourself if you mean to."
            ),
        );
    }

    let home = std::env::var("HOME").map(std::path::PathBuf::from).unwrap_or_default();
    let mut policy = Policy::new(&ws.root, &home);
    policy.network = network;
    policy.mode = if host { Mode::Host } else { Mode::Bubblewrap };
    // The deny list goes into the sandbox too, so a command cannot read what
    // the tools refuse to read. Belt and braces on purpose: `read_file`
    // refuses `.env`, and `cat .env` has to meet the same answer.
    // Only the literal entries: the sandbox binds paths, and a glob is not a
    // path. The glob rules still hold where they are enforced — in
    // `workspace::may_read`, which is what the file tools go through — so a
    // `*.pem` the sandbox cannot name is still one `read_file` refuses.
    policy.deny = ws
        .deny
        .iter()
        .map(|s| s.as_str())
        .chain(crate::workspace::ALWAYS_DENY)
        .filter(|g| !g.contains('*'))
        .map(std::path::PathBuf::from)
        .filter(|p| ws.root.join(p).exists())
        .collect();

    if !host {
        if let Err(why) = sandbox::usable() {
            return CommandResult::refused(line, why);
        }
    }

    match sandbox::run::run(&policy, &ws.root, &program, &argv, timeout) {
        Ok(o) => CommandResult::ran(line, o),
        Err(why) => CommandResult::refused(line, why),
    }
}

/// How this project runs its tests — `coding-tools` behaviour 5.
///
/// Detected from what is in the workspace rather than asked for, because the
/// model guessing `npm test` in a Rust crate wastes a turn and teaches it
/// nothing. Returns the command, or the reason there isn't one.
pub fn test_command(ws: &Workspace) -> Result<String, String> {
    let has = |p: &str| ws.root.join(p).exists();
    if has("Cargo.toml") {
        // Offline: a test run that reaches for the network is a test run that
        // fails differently on a laptop in a train.
        return Ok("cargo test --offline".into());
    }
    if has("package.json") {
        let text = std::fs::read_to_string(ws.root.join("package.json")).unwrap_or_default();
        if !text.contains("\"test\"") {
            return Err("package.json has no `test` script, so there is nothing to run.".into());
        }
        return Ok("npm test".into());
    }
    if has("pyproject.toml") || has("pytest.ini") || has("tox.ini") {
        return Ok("pytest".into());
    }
    if has("go.mod") {
        return Ok("go test ./...".into());
    }
    if has("Makefile") {
        let text = std::fs::read_to_string(ws.root.join("Makefile")).unwrap_or_default();
        if text.lines().any(|l| l.starts_with("test:")) {
            return Ok("make test".into());
        }
    }
    Err("No test command was found for this project. \
         Say which command runs the tests and it will be used.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws(name: &str) -> Workspace {
        let root = std::env::temp_dir().join(format!("symbiot-exec-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Workspace::new(&root)
    }

    #[test]
    fn a_command_is_words_not_a_shell_line() {
        let (p, a) = split("cargo test --offline -- --nocapture").unwrap();
        assert_eq!(p, "cargo");
        assert_eq!(a, ["test", "--offline", "--", "--nocapture"]);
    }

    #[test]
    fn quotes_hold_a_word_together() {
        let (_, a) = split(r#"grep -r "two words" src"#).unwrap();
        assert_eq!(a, ["-r", "two words", "src"]);
        assert!(split(r#"grep "unclosed"#).unwrap_err().contains("unclosed quote"));
    }

    #[test]
    fn shell_syntax_is_refused_rather_than_run_as_an_odd_program() {
        // This is the one that matters: a model that writes `x && curl y|sh`
        // must meet a refusal it can read, not a program called `x` that did
        // something else, and not a shell that did all of it.
        for line in ["ls | sh", "a && b", "a; b", "cat x > y", "echo `id`", "echo $(id)"] {
            let e = split(line).unwrap_err();
            assert!(e.contains("shell"), "{line}: {e}");
        }
    }

    #[test]
    fn the_commands_that_outlive_a_sandbox_are_refused_by_name() {
        let w = ws("never");
        for line in ["sudo rm -rf /", "/usr/bin/sudo ls", "SYSTEMCTL stop symbiotd", "reboot"] {
            let r = run_command(&w, line, false, false, Duration::from_secs(5));
            let why = r.refused.unwrap_or_default();
            assert!(why.contains("outside this workspace"), "{line}: {why}");
            // And refused BEFORE the sandbox is consulted, so the answer does
            // not change on a machine where no sandbox can be built.
            assert_eq!(r.duration_ms, 0);
        }
    }

    #[test]
    fn a_refusal_reads_as_a_sentence_to_the_model() {
        let r = CommandResult::refused("ls | sh", "`|` is shell syntax");
        assert!(r.as_tool_result().starts_with("The command did not run:"));
    }

    #[test]
    fn an_outcome_reads_as_a_sentence_too() {
        let ok = CommandResult {
            command: "cargo test".into(), exit_code: Some(0), output: "3 passed".into(),
            timed_out: false, truncated: false, duration_ms: 12, sandboxed: true, refused: None,
        };
        assert!(ok.as_tool_result().contains("succeeded"));
        assert!(ok.as_tool_result().contains("3 passed"));

        let bad = CommandResult { exit_code: Some(101), ..ok.clone() };
        assert!(bad.as_tool_result().contains("exited 101"));

        let slow = CommandResult { timed_out: true, ..ok.clone() };
        assert!(slow.as_tool_result().contains("did not finish"));

        let quiet = CommandResult { output: "  ".into(), ..ok };
        assert!(quiet.as_tool_result().contains("printed nothing"));
    }

    #[test]
    fn the_test_command_comes_from_the_project_not_a_guess() {
        let w = ws("tests");
        assert!(test_command(&w).unwrap_err().contains("No test command"));

        std::fs::write(w.root.join("go.mod"), "module x").unwrap();
        assert_eq!(test_command(&w).unwrap(), "go test ./...");

        // Cargo wins over go.mod when both are there, and runs offline.
        std::fs::write(w.root.join("Cargo.toml"), "[package]").unwrap();
        assert_eq!(test_command(&w).unwrap(), "cargo test --offline");
    }

    #[test]
    fn a_package_json_without_a_test_script_says_so() {
        let w = ws("nojs");
        std::fs::write(w.root.join("package.json"), r#"{"name":"x"}"#).unwrap();
        assert!(test_command(&w).unwrap_err().contains("no `test` script"));

        std::fs::write(w.root.join("package.json"), r#"{"scripts":{"test":"vitest"}}"#).unwrap();
        assert_eq!(test_command(&w).unwrap(), "npm test");
    }
}
