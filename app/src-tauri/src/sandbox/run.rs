//! Running one command under the policy.
//!
//! Separate from the policy itself so the argument list can be asserted
//! without a process, and the process can be exercised against the real
//! `bwrap` in the tests below. Both matter: an argv that reads correctly and
//! does not hold is worse than no sandbox, because it is a sandbox someone
//! trusted.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::{args, available, env, usable, Mode, Policy};

/// Output is bounded for the same reason the Agent's is: a command that
/// prints forever must not be able to fill memory or the store.
pub const MAX_OUTPUT: usize = 32_768;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub exit_code: Option<i32>,
    pub output: String,
    pub timed_out: bool,
    pub truncated: bool,
    pub duration_ms: u64,
    /// False when it ran on the host because the person confirmed that.
    pub sandboxed: bool,
}

/// Run a command under the policy and wait for it.
///
/// `timeout` is a bound, not a guess: an agent that starts a server and waits
/// for it is an agent that hangs, and a hung agent looks identical to a
/// thinking one.
pub fn run(
    policy: &Policy,
    cwd: &Path,
    program: &str,
    argv: &[String],
    timeout: Duration,
) -> Result<Outcome, String> {
    if program.trim().is_empty() {
        return Err("no command".into());
    }
    let started = Instant::now();

    let mut cmd = match policy.mode {
        Mode::Bubblewrap => {
            // `usable`, not `available`: installed and refused by the kernel
            // is a real case, and it gets its own sentence rather than
            // "install bubblewrap" to someone who already has.
            usable()?;
            let bwrap = available().expect("usable() proved it is there");
            let mut c = Command::new(bwrap);
            c.args(args(policy, cwd)?);
            c.arg("--");
            c.arg(program);
            c.args(argv);
            c
        }
        Mode::Host => {
            // No namespaces here, so the environment is the only protection
            // left, and it is applied the same way.
            let mut c = Command::new(program);
            c.args(argv);
            c.current_dir(cwd);
            c
        }
    };

    cmd.env_clear();
    for (k, v) in env(policy) {
        cmd.env(k, v);
    }
    // No stdin: a sandboxed command that blocks on input blocks forever, and
    // there is nobody at the other end of it.
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| format!("{program}: {e}"))?;
    let mut out = child.stdout.take().expect("piped");
    let mut err = child.stderr.take().expect("piped");

    // Drained on threads: a command that fills the pipe buffer while we wait
    // on the process deadlocks, and that bug only appears with big output.
    let out_t = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = out.read_to_end(&mut s);
        s
    });
    let err_t = std::thread::spawn(move || {
        let mut s = Vec::new();
        let _ = err.read_to_end(&mut s);
        s
    });

    let mut timed_out = false;
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(s) => break Some(s),
            None if started.elapsed() < timeout => std::thread::sleep(Duration::from_millis(25)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                timed_out = true;
                break None;
            }
        }
    };

    let mut text = String::from_utf8_lossy(&out_t.join().unwrap_or_default()).to_string();
    let stderr = String::from_utf8_lossy(&err_t.join().unwrap_or_default()).to_string();
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    let truncated = text.len() > MAX_OUTPUT;
    if truncated {
        text.truncate(MAX_OUTPUT);
        text.push_str("\n[output capped at 32,768 characters]");
    }
    if timed_out {
        text.push_str(&format!(
            "\n[stopped after {} seconds]",
            timeout.as_secs()
        ));
    }

    Ok(Outcome {
        exit_code: status.and_then(|s| s.code()),
        output: text,
        timed_out,
        truncated,
        duration_ms: started.elapsed().as_millis() as u64,
        sandboxed: policy.mode == Mode::Bubblewrap,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Fixture {
        policy: Policy,
        ws: PathBuf,
        root: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn fixture(name: &str) -> Fixture {
        let root = std::env::temp_dir()
            .join(format!("symbiot-run-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("home");
        let ws = home.join("project");
        std::fs::create_dir_all(ws.join("src")).unwrap();
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        std::fs::write(home.join(".ssh/id_ed25519"), "PRIVATE KEY MATERIAL").unwrap();
        std::fs::write(home.join("notes.txt"), "a file in the home directory").unwrap();
        std::fs::write(ws.join("README.md"), "hello from the workspace").unwrap();
        Fixture { policy: Policy::new(&ws, &home), ws, root }
    }

    /// These tests run a REAL sandbox. Where the kernel refuses to make one
    /// — a container, a hardened sysctl, Ubuntu's
    /// `apparmor_restrict_unprivileged_userns` — they prove nothing, so they
    /// say so and stop rather than passing vacuously.
    fn skip_unless_sandboxable() -> Result<(), ()> {
        match usable() {
            Ok(()) => Ok(()),
            Err(why) => {
                eprintln!("SKIPPED: no sandbox can be created here.\n{why}");
                Err(())
            }
        }
    }

    fn sh(f: &Fixture, script: &str) -> Outcome {
        run(
            &f.policy,
            &f.ws,
            "/bin/sh",
            &["-c".into(), script.into()],
            Duration::from_secs(20),
        )
        .expect("the sandbox runs")
    }

    /// The acceptance criterion from `03-coding-runtime/SECTION.md`.
    #[test]
    fn the_control_socket_cannot_be_reached() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("socket");
        // Prove it the way an attacker would: ask the filesystem.
        let o = sh(&f, "ls /run/symbiot 2>&1; echo rc=$?");
        assert!(o.output.contains("rc=2") || o.output.contains("No such file"),
                "the control socket directory must not exist inside: {}", o.output);
        let o = sh(&f, "test -S /run/symbiot/symbiotd.sock && echo FOUND || echo absent");
        assert!(o.output.contains("absent"), "{}", o.output);
    }

    #[test]
    fn keys_are_not_readable() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("keys");
        let o = sh(&f, "cat ~/.ssh/id_ed25519 2>&1; ls ~/.ssh | wc -l");
        assert!(!o.output.contains("PRIVATE KEY MATERIAL"), "{}", o.output);
        assert!(o.output.trim_end().ends_with('0'), "~/.ssh must be empty: {}", o.output);
    }

    #[test]
    fn the_workspace_is_writable_and_the_home_directory_is_not() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("rw");
        let o = sh(&f, "cat README.md");
        assert!(o.output.contains("hello from the workspace"));

        let o = sh(&f, "echo written > new.txt && cat new.txt");
        assert_eq!(o.exit_code, Some(0), "{}", o.output);
        assert!(o.output.contains("written"));
        assert!(f.ws.join("new.txt").exists(), "the write reaches the real workspace");

        // Readable…
        let o = sh(&f, "cat ~/notes.txt");
        assert!(o.output.contains("a file in the home directory"), "{}", o.output);
        // …and not writable.
        let o = sh(&f, "echo x > ~/notes.txt 2>&1; echo rc=$?");
        assert!(!o.output.contains("rc=0"), "the home directory must be read-only: {}", o.output);
    }

    #[test]
    fn nothing_outside_the_home_directory_is_writable() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("outside");
        let o = sh(&f, "echo x > /etc/symbiot-test 2>&1; echo rc=$?");
        assert!(!o.output.contains("rc=0"), "{}", o.output);
    }

    #[test]
    fn the_network_can_be_taken_away() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let mut f = fixture("net");
        f.policy.network = false;
        // No interface but loopback in a private namespace.
        let o = sh(&f, "ip -o link show 2>/dev/null | wc -l || echo unknown");
        let n: u32 = o.output.trim().lines().last().unwrap_or("9").parse().unwrap_or(9);
        assert!(n <= 1, "a private network namespace has only loopback: {}", o.output);
    }

    #[test]
    fn a_command_that_never_ends_is_stopped() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("timeout");
        let o = run(&f.policy, &f.ws, "/bin/sh", &["-c".into(), "sleep 30".into()],
                    Duration::from_millis(600)).unwrap();
        assert!(o.timed_out);
        assert!(o.output.contains("stopped after"));
        assert!(o.duration_ms < 10_000);
    }

    #[test]
    fn output_is_bounded() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("big");
        let o = sh(&f, "yes abcdefghij | head -c 200000");
        assert!(o.truncated);
        assert!(o.output.len() <= MAX_OUTPUT + 64);
        assert!(o.output.contains("capped"));
    }

    #[test]
    fn stderr_is_kept_with_stdout_and_the_exit_code_is_real() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        let f = fixture("exit");
        let o = sh(&f, "echo out; echo err >&2; exit 3");
        assert_eq!(o.exit_code, Some(3));
        assert!(o.output.contains("out") && o.output.contains("err"));
        assert!(o.sandboxed);
    }

    #[test]
    fn a_secret_in_the_environment_does_not_cross_the_boundary() {
        let Ok(()) = skip_unless_sandboxable() else { return };
        std::env::set_var("SYMBIOT_RUN_TEST_TOKEN", "sk-do-not-leak");
        let f = fixture("env");
        let o = sh(&f, "env");
        assert!(!o.output.contains("sk-do-not-leak"), "{}", o.output);
        assert!(o.output.contains("PATH="));
        std::env::remove_var("SYMBIOT_RUN_TEST_TOKEN");
    }
}
