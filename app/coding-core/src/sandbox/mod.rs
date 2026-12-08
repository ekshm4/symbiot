//! The sandbox every command the coding agent runs goes through — D-019 and
//! `02-backend/03-coding-runtime/sandbox`.
//!
//! The agent is a program that reads text off the internet and decides what to
//! run. The sandbox is the thing that makes that acceptable: the workspace is
//! writable, the rest of the home directory is readable but not writable, the
//! directories where people keep keys are not there at all, and Symbiot's own
//! control socket cannot be reached from inside — so an agent that is talked
//! into trying cannot pause capture, revoke a device or unblock an address.
//!
//! What this file builds is an argument list, and that is deliberate: the
//! argument list is the policy, so the policy can be asserted in a test
//! without running anything. The tests then also run it, because an argv that
//! looks right and does not hold is worse than no sandbox.

use std::path::{Path, PathBuf};

pub mod run;

/// Where the Agent's control socket lives. Never bound into a sandbox.
///
/// Named here rather than inlined so the test that proves it unreachable and
/// the code that leaves it out cannot drift apart.
pub const CONTROL_SOCKET_DIR: &str = "/run/symbiot";

/// Directories whose contents are credentials. Replaced with empty tmpfs, not
/// merely unbound: a missing directory is a hint to look elsewhere, while an
/// empty one is simply empty.
pub const SECRET_DIRS: [&str; 8] = [
    ".ssh",
    ".aws",
    ".gnupg",
    ".config/gcloud",
    ".kube",
    ".docker",
    ".netrc",
    ".config/symbiot",
];

/// Environment variables never passed in. The name test is deliberately broad:
/// a variable called `MY_PROJECT_TOKEN` is a token.
const SECRET_ENV_PARTS: [&str; 8] = [
    "key", "token", "secret", "password", "passwd", "credential", "session", "auth",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The default: everything below applies.
    Bubblewrap,
    /// `coding.sandbox = "host"`, or "Run on host" for one command. The
    /// caller is responsible for the confirmation that permits it.
    Host,
}

#[derive(Debug, Clone)]
pub struct Policy {
    /// The one directory the command may write to.
    pub workspace: PathBuf,
    pub home: PathBuf,
    pub mode: Mode,
    /// `coding.sandbox_network`. Off means a private network namespace, so a
    /// command cannot reach the LAN either.
    pub network: bool,
    /// Paths inside the workspace the agent may not read or write —
    /// `.env`, keys, anything `workspace-schema.md` denies.
    pub deny: Vec<PathBuf>,
}

impl Policy {
    pub fn new(workspace: impl Into<PathBuf>, home: impl Into<PathBuf>) -> Self {
        Self {
            workspace: workspace.into(),
            home: home.into(),
            mode: Mode::Bubblewrap,
            network: true,
            deny: Vec::new(),
        }
    }
}

/// Where `bwrap` is, if it is anywhere.
pub fn available() -> Option<PathBuf> {
    std::env::var("PATH")
        .ok()?
        .split(':')
        .map(|d| Path::new(d).join("bwrap"))
        .find(|p| p.is_file())
}

/// Behaviour 3: what to say when it is missing.
///
/// The agent refuses to run commands rather than running them unsandboxed.
/// "Run on host" stays available per command, with its confirmation — so the
/// person can still get work done, having been told what they are choosing.
pub const MISSING: &str =
    "bubblewrap is not installed, so commands cannot be sandboxed and will not be run. \
     Install it with `sudo apt install bubblewrap` (Debian/Ubuntu) or \
     `sudo dnf install bubblewrap` (Fedora). You can still run a command on the host \
     by confirming it one at a time.";

/// Installed, and refused by the kernel.
///
/// A different sentence from `MISSING` because it is a different problem with
/// a different fix, and "install bubblewrap" to someone who already has it is
/// the kind of message that makes people stop reading messages. It happens
/// inside containers, under hardened sysctls, and on Ubuntu with
/// `kernel.apparmor_restrict_unprivileged_userns=1`.
pub const BLOCKED: &str =
    "bubblewrap is installed but this system will not let it create a sandbox, so \
     commands will not be run. On Ubuntu 24.04 and later this is the default: \
     AppArmor restricts unprivileged user namespaces, and bwrap has no profile \
     permitting it. Install the one Symbiot ships:\n\n  \
     sudo install -m644 packaging/apparmor/symbiot-bwrap /etc/apparmor.d/\n  \
     sudo apparmor_parser -r /etc/apparmor.d/symbiot-bwrap\n\n\
     You can still run a command on the host by confirming it one at a time.";

/// Whether a sandbox can actually be created here, not merely installed.
///
/// Probed by making one, because the only honest answer comes from trying:
/// the binary being present says nothing about whether the kernel will allow
/// a user namespace, and a check that reads a sysctl would be guessing at the
/// several reasons it can fail.
pub fn usable() -> Result<(), String> {
    let bwrap = available().ok_or_else(|| MISSING.to_string())?;
    let mut cmd = std::process::Command::new(bwrap);
    cmd.arg("--unshare-user");
    // The SAME list the real policy uses, rather than a hand-written subset.
    //
    // It was a subset — /usr, /bin and /lib — and it left out /lib64, where
    // the ELF interpreter lives. So every probe failed with
    // `execvp /bin/true: No such file or directory`, which is what exec
    // reports when a binary's INTERPRETER is missing, not the binary. The
    // Ubuntu 24.04 acceptance run caught it: the AppArmor profile loaded,
    // the kernel allowed the namespace, and `usable()` still answered
    // BLOCKED — telling the person to fix something that was not broken.
    //
    // Built from SYSTEM_RO so the probe cannot drift from the policy again.
    for dir in SYSTEM_RO {
        if Path::new(dir).exists() {
            cmd.args(["--ro-bind", dir, dir]);
        }
    }
    let probe = probe_binary().ok_or_else(|| {
        format!("{MISSING}\n(no trivial binary to test a sandbox with)")
    })?;
    let out = cmd
        .arg(&probe)
        .output()
        .map_err(|e| format!("{MISSING}\n({e})"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(BLOCKED.to_string())
    }
}

/// A binary that does nothing and exits 0, wherever this distribution keeps it.
///
/// `/bin/true` is not a safe constant: on a merged-`/usr` system `/bin` is a
/// symlink, and on others `true` is not in `/usr/bin`. Resolved from the host
/// so the probe runs the file that is actually there.
fn probe_binary() -> Option<String> {
    ["/usr/bin/true", "/bin/true", "/usr/bin/env"]
        .into_iter()
        .find(|p| Path::new(p).is_file())
        .map(str::to_string)
}

/// Read-only system paths. A command needs an operating system to be a
/// command; none of these is writable, and `/run` is absent entirely, which
/// is what puts the control socket out of reach.
const SYSTEM_RO: [&str; 6] = ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc"];

/// The argument list for one command.
///
/// Returns the args to `bwrap`, NOT including the program itself — the caller
/// appends the command. Fails only when the policy is incoherent; a missing
/// `bwrap` is the caller's check, because the message for that is a sentence
/// for a person rather than an error for a log.
pub fn args(policy: &Policy, cwd: &Path) -> Result<Vec<String>, String> {
    if policy.mode == Mode::Host {
        return Err("a host command has no sandbox arguments".into());
    }
    let ws = policy
        .workspace
        .canonicalize()
        .map_err(|e| format!("{}: {e}", policy.workspace.display()))?;
    if !ws.is_dir() {
        return Err(format!("{} is not a directory", ws.display()));
    }
    // A workspace at `/` or at the home directory would make every rule below
    // meaningless by making everything writable.
    if ws == Path::new("/") || ws == policy.home {
        return Err(format!(
            "{} is too broad to be a workspace; choose a project directory",
            ws.display()
        ));
    }

    let s = |p: &Path| p.display().to_string();
    let mut a: Vec<String> = Vec::new();
    let mut push = |args: &[&str]| a.extend(args.iter().map(|x| x.to_string()));

    // Namespaces first. `--unshare-all` then selectively sharing the network
    // is the order that fails closed: a typo leaves the network OFF.
    push(&["--unshare-all", "--die-with-parent"]);
    if policy.network {
        push(&["--share-net"]);
    }
    // A new session, so the command cannot push characters into the terminal
    // that started it with TIOCSTI.
    push(&["--new-session"]);

    for dir in SYSTEM_RO {
        if Path::new(dir).exists() {
            push(&["--ro-bind", dir, dir]);
        }
    }
    push(&["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
    // `/run` is a tmpfs rather than a bind: that is what makes
    // `/run/symbiot/symbiotd.sock` ENOENT inside. Everything else in /run is
    // a convenience the agent does not need.
    push(&["--tmpfs", "/run"]);

    // The home directory readable, so a command can find its own config, and
    // not writable, so it cannot change one.
    let home = s(&policy.home);
    if policy.home.exists() {
        push(&["--ro-bind", &home, &home]);
    }
    // Then the credential directories, emptied. After the home bind, so they
    // override it.
    for secret in SECRET_DIRS {
        let p = policy.home.join(secret);
        let sp = s(&p);
        push(&["--tmpfs", &sp]);
    }

    // The workspace, writable. Last, so nothing above can shadow it.
    let ws_s = s(&ws);
    push(&["--bind", &ws_s, &ws_s]);

    // Deny paths inside it: emptied the same way, which is why they are
    // applied after the workspace bind.
    for deny in &policy.deny {
        let p = if deny.is_absolute() { deny.clone() } else { ws.join(deny) };
        if !p.starts_with(&ws) {
            return Err(format!("{} is outside the workspace", p.display()));
        }
        let sp = s(&p);
        if p.is_dir() {
            push(&["--tmpfs", &sp]);
        } else if p.exists() {
            // A file cannot be tmpfs'd; bind /dev/null over it so a read
            // returns nothing rather than its contents.
            push(&["--ro-bind", "/dev/null", &sp]);
        }
    }

    let cwd_s = s(cwd);
    push(&["--chdir", &cwd_s]);
    Ok(a)
}

/// The environment a sandboxed command gets.
///
/// Allow-listed rather than filtered: a deny list has to be complete to be
/// correct, and nobody's deny list is. What a build needs is a short list.
pub fn env(policy: &Policy) -> Vec<(String, String)> {
    let keep = ["PATH", "LANG", "LC_ALL", "TERM", "TZ", "USER", "LOGNAME"];
    let mut out: Vec<(String, String)> = keep
        .iter()
        .filter_map(|k| std::env::var(k).ok().map(|v| (k.to_string(), v)))
        .collect();
    out.push(("HOME".into(), policy.home.display().to_string()));
    out
}

/// Whether a variable name looks like a secret. Used by the test that proves
/// `env()` does not carry one, and by the host path, which has no namespaces
/// to hide behind.
pub fn is_secret_env(name: &str) -> bool {
    let n = name.to_lowercase();
    SECRET_ENV_PARTS.iter().any(|p| n.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("symbiot-sbx-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn policy(name: &str) -> (Policy, PathBuf, PathBuf) {
        let root = tmp(name);
        let home = root.join("home");
        let ws = home.join("project");
        std::fs::create_dir_all(ws.join("src")).unwrap();
        std::fs::create_dir_all(home.join(".ssh")).unwrap();
        std::fs::write(home.join(".ssh/id_ed25519"), "PRIVATE KEY").unwrap();
        std::fs::write(ws.join("README.md"), "hello").unwrap();
        (Policy::new(&ws, &home), ws, root)
    }

    #[test]
    fn the_control_socket_is_never_bound() {
        // The one that matters most: an agent talked into reaching Symbiot's
        // socket would be able to pause capture or unblock an address, and
        // none of that goes through a plan anybody confirmed.
        let (p, ws, _root) = policy("socket");
        let a = args(&p, &ws).unwrap();
        assert!(!a.iter().any(|x| x.contains(CONTROL_SOCKET_DIR)),
                "nothing may name the control socket directory");
        // /run is a tmpfs, so the path simply is not there.
        let run = a.windows(2).find(|w| w[1] == "/run").expect("/run is handled");
        assert_eq!(run[0], "--tmpfs");
    }

    #[test]
    fn the_workspace_is_the_only_writable_place() {
        let (p, ws, _root) = policy("writable");
        let a = args(&p, &ws).unwrap();
        let binds: Vec<_> = a.windows(3).filter(|w| w[0] == "--bind").collect();
        assert_eq!(binds.len(), 1, "exactly one read-write bind");
        assert!(binds[0][1].contains("project"));
        // And the home directory is bound read-only, not read-write.
        assert!(a.windows(2).any(|w| w[0] == "--ro-bind" && w[1].ends_with("/home")));
    }

    #[test]
    fn credential_directories_are_emptied_not_merely_unbound() {
        // An absent ~/.ssh is a hint to look somewhere else. An empty one is
        // just empty.
        let (p, ws, _root) = policy("creds");
        let a = args(&p, &ws).unwrap();
        for secret in SECRET_DIRS {
            assert!(
                a.windows(2).any(|w| w[0] == "--tmpfs" && w[1].ends_with(secret)),
                "{secret} is not emptied"
            );
        }
    }

    #[test]
    fn the_network_is_off_unless_asked_for() {
        let (mut p, ws, _root) = policy("net");
        p.network = false;
        let off = args(&p, &ws).unwrap();
        assert!(off.contains(&"--unshare-all".to_string()));
        assert!(!off.contains(&"--share-net".to_string()));

        p.network = true;
        assert!(args(&p, &ws).unwrap().contains(&"--share-net".to_string()));
    }

    #[test]
    fn a_workspace_that_is_everything_is_refused() {
        // A workspace at $HOME would make every rule above meaningless by
        // making the whole home directory writable.
        let (mut p, ws, _root) = policy("broad");
        p.workspace = p.home.clone();
        assert!(args(&p, &ws).unwrap_err().contains("too broad"));

        p.workspace = PathBuf::from("/");
        assert!(args(&p, &ws).unwrap_err().contains("too broad"));
    }

    #[test]
    fn a_deny_path_outside_the_workspace_is_refused() {
        let (mut p, ws, _root) = policy("deny");
        p.deny = vec![PathBuf::from("/etc/shadow")];
        assert!(args(&p, &ws).unwrap_err().contains("outside the workspace"));
    }

    #[test]
    fn the_environment_carries_no_secret() {
        let (p, _ws, _root) = policy("env");
        // Set one, the way a developer's shell is full of them.
        std::env::set_var("SYMBIOT_TEST_API_TOKEN", "sk-secret");
        let e = env(&p);
        assert!(!e.iter().any(|(k, _)| is_secret_env(k)), "{e:?}");
        assert!(!e.iter().any(|(_, v)| v == "sk-secret"));
        // And the basics a command needs are there.
        assert!(e.iter().any(|(k, _)| k == "PATH"));
        assert!(e.iter().any(|(k, v)| k == "HOME" && v.contains("home")));
        std::env::remove_var("SYMBIOT_TEST_API_TOKEN");
    }

    #[test]
    fn is_secret_env_is_broad_on_purpose() {
        for name in ["AWS_SECRET_ACCESS_KEY", "GITHUB_TOKEN", "MY_PROJECT_TOKEN",
                     "DB_PASSWORD", "ANTHROPIC_API_KEY", "SESSION_ID"] {
            assert!(is_secret_env(name), "{name}");
        }
        for name in ["PATH", "HOME", "LANG", "TERM", "EDITOR"] {
            assert!(!is_secret_env(name), "{name}");
        }
    }

    #[test]
    fn the_probe_binds_everything_the_real_policy_binds() {
        // The bug this exists for: the probe bound /usr, /bin and /lib but not
        // /lib64, so the ELF interpreter was absent and every probe failed
        // with "execvp: No such file or directory" — reported to the person
        // as "this system will not let bwrap create a sandbox", which was a
        // lie on every machine where it worked. Both lists are now one list;
        // this asserts they stay one.
        let (p, ws, _root) = policy("probe");
        let real = args(&p, &ws).unwrap();
        for dir in SYSTEM_RO {
            if !Path::new(dir).exists() {
                continue;
            }
            assert!(
                real.windows(2).any(|w| w[0] == "--ro-bind" && w[1] == dir),
                "the real policy stopped binding {dir}; the probe builds from \
                 the same list, so this is the test that should fail first"
            );
        }
        // And the probe binary must exist, or `usable()` can only ever fail.
        let probe = probe_binary().expect("no trivial binary on this system");
        assert!(Path::new(&probe).is_file(), "{probe}");
    }

    #[test]
    fn the_probe_binary_is_not_a_hardcoded_bin_path() {
        // /bin is a symlink on every merged-/usr distribution, which is all
        // the current ones; resolving it from the host is what makes the
        // probe portable.
        let probe = probe_binary().unwrap();
        assert!(Path::new(&probe).is_file());
    }

    #[test]
    fn missing_bubblewrap_says_how_to_install_it_and_what_still_works() {
        assert!(MISSING.contains("apt install bubblewrap"));
        assert!(MISSING.contains("will not be run"));
        assert!(MISSING.contains("on the host"), "the way out must be in the sentence");
    }

    #[test]
    fn a_blocked_sandbox_names_the_real_fix_rather_than_the_blunt_one() {
        // This is the DEFAULT on Ubuntu 24.04, not an edge case, so the
        // message has to be the one that actually gets someone running —
        // and it must not be "turn the restriction off for every program on
        // the machine", which is what people reach for first.
        assert!(BLOCKED.contains("AppArmor"));
        assert!(BLOCKED.contains("apparmor_parser"));
        assert!(BLOCKED.contains("symbiot-bwrap"));
        assert!(!BLOCKED.contains("apparmor_restrict_unprivileged_userns=0"));
        assert!(BLOCKED.contains("on the host"));
    }

    #[test]
    fn the_shipped_profile_grants_a_namespace_and_no_files() {
        // The profile is the security boundary's permission slip. If it ever
        // grants file access, the sandbox's own rules stop being the thing
        // that decides what a command can see.
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../packaging/apparmor/symbiot-bwrap");
        let text = std::fs::read_to_string(&p)
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(text.contains("userns,"), "it must grant the namespace");
        assert!(text.contains("/usr/bin/bwrap"));
        // No file rules: no `/** r`, no `owner` paths, nothing but userns.
        for line in text.lines().map(str::trim) {
            if line.starts_with('#') || line.is_empty() { continue; }
            assert!(!line.contains(" r,") && !line.contains(" rw,") && !line.contains(" w,"),
                    "the profile grants a file rule: {line}");
        }
    }
}
