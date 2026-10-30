//! Bounded, read-only configuration policy evaluation.
//! A partial policy result never represents a passing security assessment.
use crate::store::ModuleStore;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
#[cfg(test)]
use std::fs;
use std::fs::File;
use std::io::Read;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Component, Path};

pub const MAX_POLICY_BYTES: usize = 128 * 1024;
pub const MAX_CHECKS: usize = 64;
pub const MAX_READ_BYTES: u64 = 64 * 1024;
const MAX_DEPTH: usize = 8;
const MAX_PATH_ENTRIES: usize = 8_192;
const MAX_MOUNTINFO_BYTES: u64 = 256 * 1024;
const MAX_MOUNTINFO_LINES: usize = 4_096;
const MAX_APT_FILES: usize = 128;
const MAX_APT_BYTES: usize = 256 * 1024;
const MAX_AGENT_PATH_BYTES: usize = 4096;
const MAX_AGENT_PATH_DIRS: usize = 16;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub applies_to: Option<AppliesTo>,
    pub checks: Vec<Check>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppliesTo {
    pub distros: Vec<String>,
    #[serde(default)]
    pub version_prefixes: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    pub id: String,
    pub title: String,
    pub why: String,
    pub fix: String,
    pub fix_technical: String,
    pub severity: u8,
    pub condition: Condition,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Condition {
    All { all: Vec<Condition> },
    Any { any: Vec<Condition> },
    Not { not: Box<Condition> },
    Leaf(Leaf),
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Leaf {
    FileExists {
        path: String,
    },
    FileMode {
        path: String,
        mode: u32,
        mask: Option<u32>,
        #[serde(default)]
        kind: Option<FileKind>,
    },
    FileOwner {
        path: String,
        uid: u32,
        #[serde(default)]
        kind: Option<FileKind>,
    },
    FileContains {
        path: String,
        pattern: String,
    },
    Sysctl {
        key: String,
        value: String,
    },
    SysctlMinimum {
        key: String,
        minimum: i64,
    },
    ServiceState {
        name: String,
        state: String,
    },
    PackageInstalled {
        name: String,
    },
    CommandOutput {
        command: String,
        pattern: String,
    },
    SshdEffective {
        setting: String,
        value: String,
    },
    SudoNopasswdAbsent,
    AptAutomaticUpdates,
    AptSecurityOriginAllowed,
    AgentPathIntegrity {
        uid: u32,
    },
    PathDirectoryIntegrity {
        path: String,
        uid: u32,
    },
    MountOptions {
        mountpoint: String,
        options: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    Regular,
    Directory,
}

fn valid_name(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 128
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}
fn valid_release_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
}
fn valid_version_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-~^+".contains(&b))
}
fn valid_path(path: &str) -> bool {
    let p = Path::new(path);
    p.is_absolute()
        && path.len() <= 1024
        && p.components()
            .all(|c| matches!(c, Component::RootDir | Component::Normal(_)))
}
fn validate_condition(condition: &Condition, depth: usize) -> Result<(), String> {
    if depth > MAX_DEPTH {
        return Err("Condition nesting exceeds the limit".into());
    }
    match condition {
        Condition::All { all } | Condition::Any { any: all } => {
            if all.is_empty() || all.len() > 16 {
                return Err("A condition group needs 1–16 children".into());
            }
            for child in all {
                validate_condition(child, depth + 1)?;
            }
        }
        Condition::Not { not } => validate_condition(not, depth + 1)?,
        Condition::Leaf(leaf) => match leaf {
            Leaf::FileExists { path }
            | Leaf::FileMode { path, .. }
            | Leaf::FileOwner { path, .. }
            | Leaf::FileContains { path, .. }
            | Leaf::PathDirectoryIntegrity { path, .. } => {
                if !valid_path(path) {
                    return Err(
                        "Check paths must be bounded absolute paths without traversal".into(),
                    );
                }
                if let Leaf::FileMode { mode, mask, .. } = leaf {
                    if *mode > 0o7777
                        || mask.is_some_and(|mask| mask > 0o7777 || *mode & !mask != 0)
                    {
                        return Err("File mode is outside 0000–7777".into());
                    }
                }
                if let Leaf::FileContains { pattern, .. } = leaf {
                    validate_pattern(pattern)?;
                }
            }
            Leaf::Sysctl { key, value } => {
                if !valid_name(key) || key.contains("..") || value.is_empty() || value.len() > 64 {
                    return Err("Invalid sysctl key or expected value".into());
                }
            }
            Leaf::SysctlMinimum { key, minimum } => {
                if !valid_name(key) || key.contains("..") || !(-1..=1_000_000).contains(minimum) {
                    return Err("Invalid sysctl key or minimum value".into());
                }
            }
            Leaf::ServiceState { name, state } => {
                if !valid_name(name)
                    || !name.as_bytes()[0].is_ascii_alphanumeric()
                    || !matches!(
                        state.as_str(),
                        "active" | "inactive" | "disabled" | "enabled"
                    )
                {
                    return Err("Invalid service name or state".into());
                }
            }
            Leaf::PackageInstalled { name } => {
                if !valid_name(name) {
                    return Err("Invalid package name".into());
                }
            }
            Leaf::SudoNopasswdAbsent
            | Leaf::AptAutomaticUpdates
            | Leaf::AptSecurityOriginAllowed
            | Leaf::AgentPathIntegrity { .. } => {}
            Leaf::MountOptions {
                mountpoint,
                options,
            } => {
                if !valid_path(mountpoint)
                    || options.is_empty()
                    || options.len() > 3
                    || options
                        .iter()
                        .any(|option| !matches!(option.as_str(), "nodev" | "nosuid" | "noexec"))
                    || options.iter().collect::<HashSet<_>>().len() != options.len()
                {
                    return Err("Invalid mount point or mount option allowlist".into());
                }
            }
            Leaf::SshdEffective { setting, value } => {
                if !matches!(
                    setting.as_str(),
                    "permitrootlogin" | "passwordauthentication" | "kbdinteractiveauthentication"
                ) || value != "no"
                {
                    return Err(
                        "SSH setting or expected value is outside the read-only allowlist".into(),
                    );
                }
            }
            Leaf::CommandOutput { command, pattern } => {
                if !matches!(command.as_str(), "uname -r" | "systemctl is-system-running") {
                    return Err("Command is not in the read-only allowlist".into());
                }
                validate_pattern(pattern)?;
            }
        },
    }
    Ok(())
}
fn validate_pattern(pattern: &str) -> Result<(), String> {
    if pattern.is_empty() || pattern.len() > 256 {
        return Err("Pattern must contain 1–256 bytes".into());
    }
    regex::Regex::new(pattern).map_err(|_| "Invalid non-backtracking pattern".to_string())?;
    Ok(())
}
pub fn parse(yaml: &str) -> Result<Policy, String> {
    if yaml.len() > MAX_POLICY_BYTES {
        return Err("Policy file exceeds 128 KiB".into());
    }
    let policy: Policy =
        serde_yaml::from_str(yaml).map_err(|e| format!("Invalid policy YAML: {e}"))?;
    if !valid_name(&policy.id)
        || policy.name.trim().is_empty()
        || policy.name.len() > 160
        || policy.description.len() > 1000
        || policy.checks.is_empty()
        || policy.checks.len() > MAX_CHECKS
    {
        return Err("Invalid policy identity, description, or check count".into());
    }
    if let Some(applies) = &policy.applies_to {
        if applies.distros.is_empty()
            || applies.distros.len() > 16
            || applies.distros.iter().any(|id| !valid_release_id(id))
            || applies.version_prefixes.len() > 16
            || applies
                .version_prefixes
                .iter()
                .any(|v| !valid_version_id(v))
        {
            return Err("Invalid distro or version applicability".into());
        }
    }
    let mut ids = HashSet::new();
    for check in &policy.checks {
        if !valid_name(&check.id)
            || !ids.insert(&check.id)
            || check.title.trim().is_empty()
            || check.title.len() > 160
            || check.why.len() > 1000
            || check.fix.len() > 1000
            || check.fix_technical.len() > 1000
            || !(1..=5).contains(&check.severity)
        {
            return Err("Invalid or duplicate check metadata".into());
        }
        validate_condition(&check.condition, 0)?;
    }
    Ok(policy)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Passed,
    Failed,
    Unknown,
}
fn open_checked(root: &Path, path: &str, read: bool) -> Result<Option<File>, String> {
    use std::ffi::CString;
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;
    if !valid_path(path) {
        return Err("Invalid check path".into());
    }
    let root = root
        .canonicalize()
        .map_err(|_| "Policy root is unavailable")?;
    let mut directory = File::open(root).map_err(|_| "Policy root is unavailable")?;
    let parts: Vec<_> = Path::new(path)
        .components()
        .filter_map(|c| match c {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    if parts.is_empty() {
        return Err("Check path must name a file".into());
    }
    for (index, part) in parts.iter().enumerate() {
        let last = index + 1 == parts.len();
        let name = CString::new(part.as_bytes()).map_err(|_| "Invalid check path")?;
        let flags = libc::O_CLOEXEC
            | libc::O_NOFOLLOW
            | if last {
                if read {
                    libc::O_RDONLY | libc::O_NONBLOCK
                } else {
                    libc::O_PATH
                }
            } else {
                libc::O_PATH | libc::O_DIRECTORY
            };
        // Each component is opened relative to the previous verified directory.
        // A symlink swap cannot escape the fixture root between checks.
        let fd = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), flags) };
        if fd < 0 {
            let error = std::io::Error::last_os_error();
            return if error.kind() == std::io::ErrorKind::NotFound {
                Ok(None)
            } else {
                Err("Check path cannot be inspected without following symlinks".into())
            };
        }
        let file = unsafe { File::from_raw_fd(fd) };
        if file
            .metadata()
            .map_err(|_| "Check path cannot be inspected")?
            .file_type()
            .is_symlink()
        {
            return Err("Check path contains a symlink".into());
        }
        directory = file;
    }
    Ok(Some(directory))
}
fn read_bounded(file: File) -> Result<String, String> {
    if !file
        .metadata()
        .map_err(|_| "Check source cannot be inspected")?
        .is_file()
    {
        return Err("Check source is not a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_READ_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "Check source cannot be read")?;
    if bytes.len() as u64 > MAX_READ_BYTES {
        return Err("Check source exceeds 64 KiB".into());
    }
    String::from_utf8(bytes).map_err(|_| "Check source is not UTF-8".into())
}
trait Probe {
    fn service(&self, name: &str, state: &str) -> Result<bool, String>;
    fn package(&self, name: &str) -> Result<bool, String>;
    fn command(&self, command: &str) -> Result<String, String>;
}
struct NoHostProbe;
impl Probe for NoHostProbe {
    fn service(&self, _: &str, _: &str) -> Result<bool, String> {
        Err("Host service state is unavailable for fixture roots".into())
    }
    fn package(&self, _: &str) -> Result<bool, String> {
        Err("Host package state is unavailable for fixture roots".into())
    }
    fn command(&self, _: &str) -> Result<String, String> {
        Err("Host command output is unavailable for fixture roots".into())
    }
}
struct HostProbe;
impl HostProbe {
    fn run(binary: &str, args: &[&str]) -> Result<(bool, String), String> {
        let mut child = std::process::Command::new(binary)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::null())
            .spawn()
            .map_err(|_| "Read-only probe is unavailable".to_string())?;
        let mut pipe = child.stdout.take().ok_or("Probe output is unavailable")?;
        let reader = std::thread::spawn(move || {
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            loop {
                let n = pipe
                    .read(&mut chunk)
                    .map_err(|_| "Probe output could not be read".to_string())?;
                if n == 0 {
                    break;
                }
                if buf.len() + n > MAX_READ_BYTES as usize {
                    return Err("Probe output exceeds the limit".to_string());
                }
                buf.extend_from_slice(&chunk[..n]);
            }
            String::from_utf8(buf).map_err(|_| "Probe output is not UTF-8".to_string())
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if std::time::Instant::now() < deadline => {
                    std::thread::sleep(std::time::Duration::from_millis(20))
                }
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = reader.join();
                    return Err("Read-only probe failed or timed out".into());
                }
            }
        };
        let output = reader
            .join()
            .map_err(|_| "Probe reader failed".to_string())??;
        Ok((status.success(), output.trim().to_string()))
    }
}
impl FileKind {
    fn matches(self, meta: &std::fs::Metadata) -> bool {
        match self {
            Self::Regular => meta.is_file(),
            Self::Directory => meta.is_dir(),
        }
    }
}
impl Probe for HostProbe {
    fn service(&self, name: &str, state: &str) -> Result<bool, String> {
        let (success, output) = if matches!(state, "disabled" | "enabled") {
            Self::run("/usr/bin/systemctl", &["is-enabled", "--", name])?
        } else {
            Self::run("/usr/bin/systemctl", &["is-active", "--", name])?
        };
        if output.is_empty() {
            return Err("Service state is unavailable".into());
        }
        let observed = output.lines().next().unwrap_or("");
        if !matches!(
            observed,
            "active"
                | "inactive"
                | "failed"
                | "disabled"
                | "enabled"
                | "masked"
                | "static"
                | "indirect"
                | "generated"
                | "transient"
                | "activating"
                | "deactivating"
        ) {
            return Err("Service state is unavailable".into());
        }
        Ok(if state == "disabled" {
            observed == "disabled" || observed == "masked"
        } else {
            observed == state && (!matches!(state, "active" | "enabled") || success)
        })
    }
    fn package(&self, name: &str) -> Result<bool, String> {
        let (success, output) = Self::run("/usr/bin/dpkg-query", &["-W", "-f=${Status}", name])?;
        if success {
            Ok(output == "install ok installed")
        } else if output.is_empty() {
            Ok(false)
        } else {
            Err("Package state is unavailable".into())
        }
    }
    fn command(&self, command: &str) -> Result<String, String> {
        let (success, output) = match command {
            "uname -r" => Self::run("/usr/bin/uname", &["-r"])?,
            "systemctl is-system-running" => {
                Self::run("/usr/bin/systemctl", &["is-system-running"])?
            }
            "sshd -T" => Self::run("/usr/sbin/sshd", &["-T"])?,
            "apt-config dump" => Self::run("/usr/bin/apt-config", &["dump"])?,
            _ => return Err("Command is not in the read-only allowlist".into()),
        };
        if output.is_empty()
            || (!success && matches!(command, "uname -r" | "sshd -T" | "apt-config dump"))
        {
            Err("Command output is unavailable".into())
        } else {
            Ok(output)
        }
    }
}

const MAX_SUDO_FILES: usize = 64;
const MAX_SUDO_BYTES: usize = 1_048_576;
const MAX_SUDO_DIRECTORY_ENTRIES: usize = 128;
const MAX_SUDO_INCLUDE_DEPTH: usize = 8;

fn simple_sudo_include_path(current: &str, argument: &str) -> Option<String> {
    if argument.is_empty()
        || argument
            .bytes()
            .any(|b| !b.is_ascii_alphanumeric() && !b"._/-".contains(&b))
    {
        return None;
    }
    let path = if argument.starts_with('/') {
        std::path::PathBuf::from(argument)
    } else {
        Path::new(current).parent()?.join(argument)
    };
    let path = path.to_str()?;
    valid_path(path).then(|| path.to_owned())
}

fn sudo_include(line: &str) -> Option<(bool, &str)> {
    for (prefix, directory) in [
        ("@includedir", true),
        ("#includedir", true),
        ("@include", false),
        ("#include", false),
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            if rest.chars().next().is_some_and(char::is_whitespace) {
                return Some((directory, rest.trim()));
            }
        }
    }
    None
}

fn active_sudo_line(line: &str) -> Option<String> {
    let mut text = String::with_capacity(line.len());
    let mut quoted = false;
    let mut escaped = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if escaped {
            text.push(' ');
            escaped = false;
        } else if ch == '\\' {
            text.push(' ');
            escaped = true;
        } else if ch == '"' {
            text.push(' ');
            quoted = !quoted;
        } else if ch == '#' && !quoted && !chars.peek().is_some_and(char::is_ascii_digit) {
            break;
        } else {
            text.push(if quoted { ' ' } else { ch });
        }
    }
    (!quoted && !escaped).then_some(text)
}

struct SudoScan {
    visited: HashSet<String>,
    files: usize,
    bytes: usize,
    found: bool,
    unknown: bool,
}

impl SudoScan {
    fn source(&mut self, root: &Path, path: &str, depth: usize) {
        if depth > MAX_SUDO_INCLUDE_DEPTH
            || self.files >= MAX_SUDO_FILES
            || !valid_path(path)
            || !self.visited.insert(path.to_owned())
        {
            self.unknown = true;
            return;
        }
        self.files += 1;
        let source = match open_checked(root, path, true) {
            Ok(Some(file)) => read_bounded(file),
            Ok(None) => Err("Sudo policy source is missing".into()),
            Err(reason) => Err(reason),
        };
        let source = match source {
            Ok(source) if self.bytes + source.len() <= MAX_SUDO_BYTES => source,
            _ => {
                self.unknown = true;
                return;
            }
        };
        self.bytes += source.len();
        let tag = regex::Regex::new(r"(?i)(?:^|[\s=,])NOPASSWD\s*:").unwrap();
        let no_auth = regex::Regex::new(r"(?i)(?:^|[\s,])!authenticate(?:[\s,]|$)").unwrap();
        for line in source.lines() {
            let line = line.trim_start();
            if let Some((directory, argument)) = sudo_include(line) {
                if let Some(include) = simple_sudo_include_path(path, argument) {
                    if directory {
                        self.directory(root, &include, depth + 1);
                    } else {
                        self.source(root, &include, depth + 1);
                    }
                } else {
                    self.unknown = true;
                }
                continue;
            }
            if line.starts_with('@') || matches!(line, "#include" | "#includedir") {
                self.unknown = true;
                continue;
            }
            if line.ends_with('\\') {
                self.unknown = true;
            }
            match active_sudo_line(line) {
                Some(active)
                    if tag.is_match(&active)
                        || (active.trim_start().starts_with("Defaults")
                            && no_auth.is_match(&active)) =>
                {
                    self.found = true
                }
                None => self.unknown = true,
                _ => {}
            }
        }
    }

    fn directory(&mut self, root: &Path, path: &str, depth: usize) {
        use std::os::fd::AsRawFd;
        if depth > MAX_SUDO_INCLUDE_DEPTH {
            self.unknown = true;
            return;
        }
        let directory = match open_checked(root, path, true) {
            Ok(Some(directory)) if directory.metadata().is_ok_and(|meta| meta.is_dir()) => {
                directory
            }
            _ => {
                self.unknown = true;
                return;
            }
        };
        // The procfd path names the already verified directory handle; entry
        // opens below still use component-wise O_NOFOLLOW from the policy root.
        let entries = match std::fs::read_dir(format!("/proc/self/fd/{}", directory.as_raw_fd())) {
            Ok(entries) => entries,
            Err(_) => {
                self.unknown = true;
                return;
            }
        };
        let mut names = Vec::new();
        let mut examined = 0;
        for entry in entries {
            examined += 1;
            if examined > MAX_SUDO_DIRECTORY_ENTRIES {
                self.unknown = true;
                return;
            }
            let entry = match entry {
                Ok(entry) => entry,
                Err(_) => {
                    self.unknown = true;
                    return;
                }
            };
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                self.unknown = true;
                return;
            };
            if name.contains('.') || name.ends_with('~') {
                continue;
            }
            names.push(name.to_owned());
        }
        names.sort();
        for name in names {
            self.source(root, &format!("{path}/{name}"), depth + 1);
        }
    }
}

fn sudo_nopasswd_result(root: &Path) -> (Outcome, Option<String>) {
    let mut scan = SudoScan {
        visited: HashSet::new(),
        files: 0,
        bytes: 0,
        found: false,
        unknown: false,
    };
    scan.source(root, "/etc/sudoers", 0);
    if scan.found {
        (Outcome::Failed, None)
    } else if scan.unknown {
        (
            Outcome::Unknown,
            Some("Sudo policy sources are incomplete or unsupported".into()),
        )
    } else {
        (Outcome::Passed, None)
    }
}

fn apt_source_value(data: &str, value: &mut Option<bool>) -> Result<(), String> {
    let assignment = regex::Regex::new(
        r#"(?i)^APT::Periodic::Unattended-Upgrade\s+"([01])"\s*;\s*(?://.*|#.*)?$"#,
    )
    .expect("fixed apt directive pattern");
    for line in data.lines() {
        let line = line.trim();
        if line.is_empty()
            || line.starts_with("//")
            || (line.starts_with('#')
                && !line.starts_with("#include")
                && !line.starts_with("#clear"))
        {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        if line.starts_with("#include")
            || line.starts_with("#clear")
            || lower.starts_with("dir::etc")
            || lower.starts_with("rootdir")
            || (lower.starts_with("apt::periodic") && line.contains('{'))
        {
            return Err("APT configuration includes or blocks need a fuller parser".into());
        }
        if lower.contains("apt::periodic::unattended-upgrade") {
            let Some(captures) = assignment.captures(line) else {
                return Err("APT unattended-upgrade directive is unsupported".into());
            };
            *value = Some(&captures[1] == "1");
        }
    }
    Ok(())
}

fn apt_automatic_updates(root: &Path, probe: &dyn Probe) -> (Outcome, Option<String>) {
    use std::os::fd::AsRawFd;
    if std::env::var_os("APT_CONFIG").is_some() {
        return (
            Outcome::Unknown,
            Some("APT_CONFIG may override the default configuration".into()),
        );
    }
    let (distro, _) = match release_identity(root) {
        Ok(identity) => identity,
        Err(reason) => return (Outcome::Unknown, Some(reason)),
    };
    if !matches!(distro.as_str(), "debian" | "ubuntu") {
        return (
            Outcome::Unknown,
            Some("Automatic APT upgrades are only checked on Debian-family systems".into()),
        );
    }
    let directory = match open_checked(root, "/etc/apt/apt.conf.d", true) {
        Ok(Some(directory)) if directory.metadata().is_ok_and(|m| m.is_dir()) => directory,
        _ => {
            return (
                Outcome::Unknown,
                Some("APT configuration directory is unavailable".into()),
            )
        }
    };
    let entries = match std::fs::read_dir(format!("/proc/self/fd/{}", directory.as_raw_fd())) {
        Ok(entries) => entries,
        Err(_) => {
            return (
                Outcome::Unknown,
                Some("APT configuration cannot be listed".into()),
            )
        }
    };
    let mut names = Vec::new();
    let mut examined = 0;
    for entry in entries {
        examined += 1;
        if examined > MAX_APT_FILES {
            return (
                Outcome::Unknown,
                Some("APT configuration file limit reached".into()),
            );
        }
        let Ok(entry) = entry else {
            return (
                Outcome::Unknown,
                Some("APT configuration entry is unreadable".into()),
            );
        };
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return (
                Outcome::Unknown,
                Some("APT configuration entry name is unsupported".into()),
            );
        };
        if !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
        {
            continue;
        }
        if name
            .rsplit_once('.')
            .is_some_and(|(_, extension)| extension != "conf")
        {
            continue;
        }
        names.push(name.to_owned());
    }
    names.sort();
    let mut setting = None;
    let mut bytes = 0usize;
    for path in names
        .into_iter()
        .map(|name| format!("/etc/apt/apt.conf.d/{name}"))
        .chain(std::iter::once("/etc/apt/apt.conf".to_owned()))
    {
        let file = match open_checked(root, &path, true) {
            Ok(Some(file)) => file,
            Ok(None) if path == "/etc/apt/apt.conf" => continue,
            _ => {
                return (
                    Outcome::Unknown,
                    Some("APT configuration source is missing or unsafe".into()),
                )
            }
        };
        let source = match read_bounded(file) {
            Ok(source) => source,
            Err(reason) => return (Outcome::Unknown, Some(reason)),
        };
        bytes += source.len();
        if bytes > MAX_APT_BYTES {
            return (
                Outcome::Unknown,
                Some("APT configuration exceeds the review limit".into()),
            );
        }
        if let Err(reason) = apt_source_value(&source, &mut setting) {
            return (Outcome::Unknown, Some(reason));
        }
    }
    match setting {
        Some(false) => (Outcome::Failed, None),
        None => (
            Outcome::Unknown,
            Some("No supported unattended-upgrade schedule was found".into()),
        ),
        Some(true) => {
            match probe.package("unattended-upgrades") {
                Ok(false) => return (Outcome::Failed, None),
                Err(reason) => return (Outcome::Unknown, Some(reason)),
                Ok(true) => {}
            }
            for state in ["active", "enabled"] {
                match probe.service("apt-daily-upgrade.timer", state) {
                    Ok(false) => return (Outcome::Failed, None),
                    Err(reason) => return (Outcome::Unknown, Some(reason)),
                    Ok(true) => {}
                }
            }
            (Outcome::Passed, None)
        }
    }
}

/// Reviews only the effective unattended-upgrades origin allowlist. A matching
/// pattern is configuration evidence, not proof a matching repository exists or
/// that an upgrade has succeeded.
fn apt_security_origin_allowed(root: &Path, probe: &dyn Probe) -> (Outcome, Option<String>) {
    if std::env::var_os("APT_CONFIG").is_some() {
        return (
            Outcome::Unknown,
            Some("APT_CONFIG may override the default configuration".into()),
        );
    }
    let (distro, _) = match release_identity(root) {
        Ok(identity) => identity,
        Err(reason) => return (Outcome::Unknown, Some(reason)),
    };
    if !matches!(distro.as_str(), "debian" | "ubuntu") {
        return (
            Outcome::Unknown,
            Some("Security APT origins are only checked on Debian-family systems".into()),
        );
    }
    let output = match probe.command("apt-config dump") {
        Ok(output) => output,
        Err(reason) => return (Outcome::Unknown, Some(reason)),
    };
    if output.len() > MAX_READ_BYTES as usize || output.lines().count() > 4_096 {
        return (
            Outcome::Unknown,
            Some("Effective APT configuration exceeds the review limit".into()),
        );
    }
    let assignment = regex::Regex::new(
        r#"(?i)^Unattended-Upgrade::(Allowed-Origins|Origins-Pattern)::\s+"([^"]{0,512})";\s*$"#,
    )
    .expect("fixed unattended-upgrades origin pattern");
    let mut seen = false;
    let mut allowed = false;
    for line in output.lines() {
        let line = line.trim();
        if !line
            .to_ascii_lowercase()
            .starts_with("unattended-upgrade::allowed-origins::")
            && !line
                .to_ascii_lowercase()
                .starts_with("unattended-upgrade::origins-pattern::")
        {
            continue;
        }
        let Some(fields) = assignment.captures(line) else {
            return (
                Outcome::Unknown,
                Some("Effective APT security origin entry is unsupported".into()),
            );
        };
        seen = true;
        let value = fields[2].trim();
        allowed |= if distro == "ubuntu" && fields[1].eq_ignore_ascii_case("Allowed-Origins") {
            value.eq_ignore_ascii_case("${distro_id}:${distro_codename}-security")
        } else if distro == "debian" && fields[1].eq_ignore_ascii_case("Origins-Pattern") {
            value.eq_ignore_ascii_case(
                "origin=Debian,codename=${distro_codename},label=Debian-Security",
            ) || value.eq_ignore_ascii_case(
                "origin=Debian,codename=${distro_codename}-security,label=Debian-Security",
            )
        } else {
            false
        };
    }
    if allowed {
        (Outcome::Passed, Some("A standard security origin is allowed in effective unattended-upgrades configuration; repository availability and successful upgrades are not verified".into()))
    } else if seen {
        (
            Outcome::Unknown,
            Some("No supported Debian or Ubuntu security origin pattern was found".into()),
        )
    } else {
        (
            Outcome::Unknown,
            Some("Effective unattended-upgrades origin entries are unavailable".into()),
        )
    }
}

fn decode_mountpoint(encoded: &str) -> Option<String> {
    let mut decoded = Vec::with_capacity(encoded.len());
    let bytes = encoded.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\' {
            let escape = bytes.get(index + 1..index + 4)?;
            let byte = match escape {
                b"040" => b' ',
                b"011" => b'\t',
                b"012" => b'\n',
                b"134" => b'\\',
                _ => return None,
            };
            decoded.push(byte);
            index += 4;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

fn mount_options(root: &Path, mountpoint: &str, required: &[String]) -> (Outcome, Option<String>) {
    let source_path = format!("/proc/{}/mountinfo", std::process::id());
    let source = match open_checked(root, &source_path, true)
        .and_then(|file| file.ok_or("Mount information is unavailable".into()))
    {
        Ok(source) => source,
        Err(reason) => return (Outcome::Unknown, Some(reason)),
    };
    let mut bytes = Vec::new();
    if source
        .take(MAX_MOUNTINFO_BYTES + 1)
        .read_to_end(&mut bytes)
        .is_err()
        || bytes.len() as u64 > MAX_MOUNTINFO_BYTES
    {
        return (
            Outcome::Unknown,
            Some("Mount information is unreadable or too large".into()),
        );
    }
    let data = match String::from_utf8(bytes) {
        Ok(data) => data,
        Err(_) => {
            return (
                Outcome::Unknown,
                Some("Mount information is not UTF-8".into()),
            )
        }
    };
    let mut found: Option<Vec<&str>> = None;
    for (index, line) in data.lines().enumerate() {
        if index >= MAX_MOUNTINFO_LINES {
            return (
                Outcome::Unknown,
                Some("Mount information exceeds the line limit".into()),
            );
        }
        let Some((before, after)) = line.split_once(" - ") else {
            return (
                Outcome::Unknown,
                Some("Mount information is malformed".into()),
            );
        };
        let fields: Vec<_> = before.split_whitespace().collect();
        if fields.len() < 6
            || fields[0].parse::<u64>().is_err()
            || fields[1].parse::<u64>().is_err()
            || after.split_whitespace().count() < 3
        {
            return (
                Outcome::Unknown,
                Some("Mount information is malformed".into()),
            );
        }
        let Some(observed_path) = decode_mountpoint(fields[4]) else {
            return (
                Outcome::Unknown,
                Some("Mount point encoding is invalid".into()),
            );
        };
        if observed_path == mountpoint {
            if found.is_some() {
                return (
                    Outcome::Unknown,
                    Some("Mount point has multiple records".into()),
                );
            }
            found = Some(fields[5].split(',').collect());
        }
    }
    let Some(options) = found else {
        return (
            Outcome::Unknown,
            Some("Exact mount point is not present".into()),
        );
    };
    for option in required {
        let opposite = match option.as_str() {
            "nodev" => "dev",
            "nosuid" => "suid",
            "noexec" => "exec",
            _ => unreachable!(),
        };
        if options.contains(&opposite) && options.contains(&option.as_str()) {
            return (Outcome::Unknown, Some("Mount options conflict".into()));
        }
    }
    if required
        .iter()
        .all(|option| options.contains(&option.as_str()))
    {
        (Outcome::Passed, None)
    } else {
        (Outcome::Failed, None)
    }
}

fn path_directory_integrity(root: &Path, path: &str, uid: u32) -> (Outcome, Option<String>) {
    use std::os::fd::AsRawFd;
    let directory = match open_checked(root, path, true) {
        Ok(Some(directory)) => directory,
        Ok(None) => {
            return (
                Outcome::Unknown,
                Some("Command directory is missing".into()),
            )
        }
        Err(reason) => return (Outcome::Unknown, Some(reason)),
    };
    let metadata = match directory.metadata() {
        Ok(metadata) => metadata,
        Err(_) => {
            return (
                Outcome::Unknown,
                Some("Command directory cannot be inspected".into()),
            )
        }
    };
    if !metadata.is_dir() || metadata.uid() != uid || metadata.permissions().mode() & 0o022 != 0 {
        return (Outcome::Failed, None);
    }
    // Inspect entries through the already verified directory handle. Never
    // follow a symlink into another path or report a pass after a partial scan.
    let entries = match std::fs::read_dir(format!("/proc/self/fd/{}", directory.as_raw_fd())) {
        Ok(entries) => entries,
        Err(_) => {
            return (
                Outcome::Unknown,
                Some("Command directory entries cannot be inspected".into()),
            )
        }
    };
    let mut uncertain = false;
    for (index, entry) in entries.enumerate() {
        if index >= MAX_PATH_ENTRIES {
            return (
                Outcome::Unknown,
                Some("Command directory entry limit reached".into()),
            );
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                return (
                    Outcome::Unknown,
                    Some("Command directory entry cannot be inspected".into()),
                )
            }
        };
        let entry_meta = match std::fs::symlink_metadata(entry.path()) {
            Ok(meta) => meta,
            Err(_) => {
                uncertain = true;
                continue;
            }
        };
        if entry_meta.file_type().is_symlink() || !(entry_meta.is_file() || entry_meta.is_dir()) {
            uncertain = true;
            continue;
        }
        if entry_meta.uid() != uid || entry_meta.permissions().mode() & 0o022 != 0 {
            return (Outcome::Failed, None);
        }
    }
    if uncertain {
        (
            Outcome::Unknown,
            Some("Command directory contains unresolved or unusual entries".into()),
        )
    } else {
        (Outcome::Passed, None)
    }
}

fn path_ancestors_controlled(root: &Path, path: &str, uid: u32) -> (Outcome, Option<String>) {
    let base = match root.canonicalize().and_then(std::fs::metadata) {
        Ok(meta) => meta,
        Err(_) => {
            return (
                Outcome::Unknown,
                Some("Policy root cannot be inspected".into()),
            )
        }
    };
    if base.uid() != uid || base.permissions().mode() & 0o022 != 0 {
        return (Outcome::Failed, None);
    }
    let mut prefix = std::path::PathBuf::from("/");
    for component in Path::new(path).components() {
        let Component::Normal(name) = component else {
            continue;
        };
        prefix.push(name);
        let Some(prefix_text) = prefix.to_str() else {
            return (
                Outcome::Unknown,
                Some("PATH ancestor name is unsupported".into()),
            );
        };
        let file = match open_checked(root, prefix_text, false) {
            Ok(Some(file)) => file,
            Ok(None) => return (Outcome::Unknown, Some("PATH ancestor is missing".into())),
            Err(reason) => return (Outcome::Unknown, Some(reason)),
        };
        let meta = match file.metadata() {
            Ok(meta) => meta,
            Err(_) => {
                return (
                    Outcome::Unknown,
                    Some("PATH ancestor cannot be inspected".into()),
                )
            }
        };
        if !meta.is_dir() || meta.uid() != uid || meta.permissions().mode() & 0o022 != 0 {
            return (Outcome::Failed, None);
        }
    }
    (Outcome::Passed, None)
}

fn agent_path_integrity(root: &Path, path: &str, uid: u32) -> (Outcome, Option<String>) {
    if path.is_empty() || path.len() > MAX_AGENT_PATH_BYTES {
        return (
            Outcome::Unknown,
            Some("Agent PATH is empty or exceeds the review limit".into()),
        );
    }
    let parts: Vec<_> = path.split(':').collect();
    if parts.len() > MAX_AGENT_PATH_DIRS {
        return (
            Outcome::Unknown,
            Some("Agent PATH has too many entries to review".into()),
        );
    }
    let mut seen = HashSet::new();
    let mut uncertainty = None;
    for part in parts {
        // Empty components resolve to the current directory. Relative or
        // traversing paths cannot be represented by a stable root-bound scan.
        if !valid_path(part) || part == "/" {
            return (
                Outcome::Unknown,
                Some("Agent PATH contains an unsupported directory".into()),
            );
        }
        if !seen.insert(part) {
            continue;
        }
        match path_ancestors_controlled(root, part, uid) {
            (Outcome::Failed, _) => return (Outcome::Failed, None),
            (Outcome::Unknown, reason) => {
                uncertainty = uncertainty.or(reason);
                continue;
            }
            (Outcome::Passed, _) => {}
        }
        match path_directory_integrity(root, part, uid) {
            (Outcome::Failed, _) => return (Outcome::Failed, None),
            (Outcome::Unknown, reason) => uncertainty = uncertainty.or(reason),
            (Outcome::Passed, _) => {}
        }
    }
    if let Some(reason) = uncertainty {
        (Outcome::Unknown, Some(reason))
    } else {
        (Outcome::Passed, None)
    }
}

fn probe_result(result: Result<bool, String>) -> (Outcome, Option<String>) {
    match result {
        Ok(true) => (Outcome::Passed, None),
        Ok(false) => (Outcome::Failed, None),
        Err(e) => (Outcome::Unknown, Some(e)),
    }
}
fn evaluate_leaf(leaf: &Leaf, root: &Path, probe: &dyn Probe) -> (Outcome, Option<String>) {
    match leaf {
        Leaf::FileExists { path } => match open_checked(root, path, false) {
            Ok(Some(_)) => (Outcome::Passed, None),
            Ok(None) => (Outcome::Failed, None),
            Err(reason) => (Outcome::Unknown, Some(reason)),
        },
        Leaf::FileMode {
            path,
            mode,
            mask,
            kind,
        } => match open_checked(root, path, false) {
            Ok(Some(file)) => match file.metadata() {
                Ok(meta) => (
                    if kind.is_some_and(|kind| !kind.matches(&meta))
                        || meta.permissions().mode() & mask.unwrap_or(0o7777) != *mode
                    {
                        Outcome::Failed
                    } else {
                        Outcome::Passed
                    },
                    None,
                ),
                Err(_) => (Outcome::Unknown, Some("File mode is unavailable".into())),
            },
            Ok(None) => (Outcome::Unknown, Some("File mode is unavailable".into())),
            Err(reason) => (Outcome::Unknown, Some(reason)),
        },
        Leaf::FileOwner { path, uid, kind } => match open_checked(root, path, false) {
            Ok(Some(file)) => match file.metadata() {
                Ok(meta) => probe_result(Ok(
                    meta.uid() == *uid && kind.is_none_or(|kind| kind.matches(&meta))
                )),
                Err(_) => (Outcome::Unknown, Some("File owner is unavailable".into())),
            },
            Ok(None) => (Outcome::Unknown, Some("File owner is unavailable".into())),
            Err(reason) => (Outcome::Unknown, Some(reason)),
        },
        Leaf::FileContains { path, pattern } => match open_checked(root, path, true)
            .and_then(|file| file.ok_or("Check source is missing".into()))
            .and_then(read_bounded)
        {
            Ok(data) => {
                let matched = regex::Regex::new(pattern).is_ok_and(|re| re.is_match(&data));
                (
                    if matched {
                        Outcome::Passed
                    } else {
                        Outcome::Failed
                    },
                    None,
                )
            }
            Err(reason) => (Outcome::Unknown, Some(reason)),
        },
        Leaf::Sysctl { key, value } => {
            let path = format!("/proc/sys/{}", key.replace('.', "/"));
            match open_checked(root, &path, true)
                .and_then(|file| file.ok_or("Sysctl source is missing".into()))
                .and_then(read_bounded)
            {
                Ok(data) => (
                    if data.trim() == value {
                        Outcome::Passed
                    } else {
                        Outcome::Failed
                    },
                    None,
                ),
                Err(reason) => (Outcome::Unknown, Some(reason)),
            }
        }
        Leaf::SysctlMinimum { key, minimum } => {
            let path = format!("/proc/sys/{}", key.replace('.', "/"));
            match open_checked(root, &path, true)
                .and_then(|file| file.ok_or("Sysctl source is missing".into()))
                .and_then(read_bounded)
            {
                Ok(data) => match data.trim().parse::<i64>() {
                    Ok(value) => (
                        if value >= *minimum {
                            Outcome::Passed
                        } else {
                            Outcome::Failed
                        },
                        None,
                    ),
                    Err(_) => (
                        Outcome::Unknown,
                        Some("Sysctl value is not an integer".into()),
                    ),
                },
                Err(reason) => (Outcome::Unknown, Some(reason)),
            }
        }
        Leaf::SudoNopasswdAbsent => sudo_nopasswd_result(root),
        Leaf::AptAutomaticUpdates => apt_automatic_updates(root, probe),
        Leaf::AptSecurityOriginAllowed => apt_security_origin_allowed(root, probe),
        Leaf::AgentPathIntegrity { uid } => match std::env::var("PATH") {
            Ok(path) => agent_path_integrity(root, &path, *uid),
            Err(_) => (Outcome::Unknown, Some("Agent PATH is unavailable".into())),
        },
        Leaf::PathDirectoryIntegrity { path, uid } => path_directory_integrity(root, path, *uid),
        Leaf::MountOptions {
            mountpoint,
            options,
        } => mount_options(root, mountpoint, options),
        Leaf::SshdEffective { setting, value } => match probe.command("sshd -T") {
            Ok(output) => {
                let matches: Vec<_> = output
                    .lines()
                    .filter_map(|line| line.split_once(' '))
                    .filter(|(name, _)| *name == setting)
                    .map(|(_, observed)| observed.trim())
                    .collect();
                if matches.len() != 1 {
                    (
                        Outcome::Unknown,
                        Some("Effective SSH setting is missing or ambiguous".into()),
                    )
                } else {
                    probe_result(Ok(matches[0] == value))
                }
            }
            Err(reason) => (Outcome::Unknown, Some(reason)),
        },
        Leaf::ServiceState { name, state } => probe_result(probe.service(name, state)),
        Leaf::PackageInstalled { name } => probe_result(probe.package(name)),
        Leaf::CommandOutput { command, pattern } => match probe.command(command) {
            Ok(output) => probe_result(Ok(
                regex::Regex::new(pattern).is_ok_and(|re| re.is_match(&output))
            )),
            Err(e) => (Outcome::Unknown, Some(e)),
        },
    }
}
fn evaluate_condition(
    condition: &Condition,
    root: &Path,
    probe: &dyn Probe,
) -> (Outcome, Option<String>) {
    match condition {
        Condition::Leaf(leaf) => evaluate_leaf(leaf, root, probe),
        Condition::Not { not } => {
            let (result, reason) = evaluate_condition(not, root, probe);
            (
                match result {
                    Outcome::Passed => Outcome::Failed,
                    Outcome::Failed => Outcome::Passed,
                    Outcome::Unknown => Outcome::Unknown,
                },
                reason,
            )
        }
        Condition::All { all } => {
            let outcomes: Vec<_> = all
                .iter()
                .map(|c| evaluate_condition(c, root, probe))
                .collect();
            if outcomes.iter().any(|(v, _)| *v == Outcome::Failed) {
                (Outcome::Failed, None)
            } else if outcomes.iter().any(|(v, _)| *v == Outcome::Unknown) {
                (
                    Outcome::Unknown,
                    Some("One or more required conditions are unknown".into()),
                )
            } else {
                (Outcome::Passed, None)
            }
        }
        Condition::Any { any } => {
            let outcomes: Vec<_> = any
                .iter()
                .map(|c| evaluate_condition(c, root, probe))
                .collect();
            if outcomes.iter().any(|(v, _)| *v == Outcome::Passed) {
                (Outcome::Passed, None)
            } else if outcomes.iter().any(|(v, _)| *v == Outcome::Unknown) {
                (
                    Outcome::Unknown,
                    Some("One or more alternative conditions are unknown".into()),
                )
            } else {
                (Outcome::Failed, None)
            }
        }
    }
}
fn preview_with_probe(policy: &Policy, root: &Path, probe: &dyn Probe) -> Value {
    let rows: Vec<_> = policy.checks.iter().map(|check| {
        let (outcome, reason) = evaluate_condition(&check.condition, root, probe);
        json!({"id":check.id,"title":check.title,"severity":check.severity,
            "status":match outcome { Outcome::Passed => "passed", Outcome::Failed => "failed", Outcome::Unknown => "unknown" },
            "reason":reason,"why":check.why,"fix":check.fix,"fix_technical":check.fix_technical})
    }).collect();
    let passed = rows.iter().filter(|r| r["status"] == "passed").count();
    let failed = rows.iter().filter(|r| r["status"] == "failed").count();
    let unknown = rows.len() - passed - failed;
    json!({"policy_id":policy.id,"policy_name":policy.name,"checks":rows,
        "passed":passed,"failed":failed,"unknown":unknown,
        "coverage":if unknown == 0 {"evaluated"} else {"partial"},
        "counts_as_pass":false})
}

fn release_value(data: &str, key: &str) -> Option<String> {
    let mut found = None;
    for line in data.lines() {
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name != key {
            continue;
        }
        if found.is_some() {
            return None;
        }
        let value = value.trim();
        let value = value
            .strip_prefix('"')
            .and_then(|v| v.strip_suffix('"'))
            .unwrap_or(value);
        found = Some(value.to_string());
    }
    found
}

fn release_identity(root: &Path) -> Result<(String, Option<String>), String> {
    // os-release permits /etc/os-release to be a symlink. Read a regular
    // /etc file first, then the vendor copy; never follow links outside root.
    for path in ["/etc/os-release", "/usr/lib/os-release"] {
        let Ok(Some(file)) = open_checked(root, path, true) else {
            continue;
        };
        let data = read_bounded(file)?;
        let id = release_value(&data, "ID").ok_or("OS release ID is unavailable")?;
        if !valid_release_id(&id) {
            return Err("OS release ID is invalid".into());
        }
        let version = release_value(&data, "VERSION_ID");
        if version.as_ref().is_some_and(|v| !valid_version_id(v)) {
            return Err("OS release version is invalid".into());
        }
        return Ok((id, version));
    }
    Err("OS release identity is unavailable".into())
}

fn applicability(policy: &Policy, root: &Path) -> (&'static str, Option<String>) {
    let Some(rule) = &policy.applies_to else {
        return ("applicable", None);
    };
    let (distro, version) = match release_identity(root) {
        Ok(identity) => identity,
        Err(reason) => return ("unknown", Some(reason)),
    };
    if !rule.distros.iter().any(|id| id == &distro) {
        return (
            "not_applicable",
            Some("Policy does not apply to this Linux distribution".into()),
        );
    }
    if !rule.version_prefixes.is_empty() {
        let Some(version) = version else {
            return ("unknown", Some("OS release version is unavailable".into()));
        };
        if !rule.version_prefixes.iter().any(|prefix| {
            version == *prefix
                || version
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with('.'))
        }) {
            return (
                "not_applicable",
                Some("Policy does not apply to this Linux release".into()),
            );
        }
    }
    ("applicable", None)
}

pub fn preview(policy: &Policy, root: &Path) -> Value {
    let (state, reason) = applicability(policy, root);
    if state != "applicable" {
        return json!({"policy_id":policy.id,"policy_name":policy.name,"checks":[],
            "passed":0,"failed":0,"unknown":0,"coverage":state,
            "applicability":state,"reason":reason,"counts_as_pass":false});
    }
    let mut result = if root == Path::new("/") {
        preview_with_probe(policy, root, &HostProbe)
    } else {
        preview_with_probe(policy, root, &NoHostProbe)
    };
    result["applicability"] = json!(state);
    result
}

pub const BUILTIN_PREVIEW_YAML: &str = include_str!("../policies/builtin/linux-preview.yml");

/// A deliberately incomplete built-in preview. Its 50 checks cover SSH base, sudoers metadata, kernel,
/// network, and account files, but not the other required baseline domains.
pub fn preview_builtin() -> Result<Value, String> {
    let policy = parse(BUILTIN_PREVIEW_YAML)?;
    let mut result = preview(&policy, Path::new("/"));
    result["coverage"] = json!("partial_baseline");
    result["minimum_full_baseline_checks"] = json!(30);
    result["observed_at"] = json!(crate::normalize::now_rfc3339());
    result["reason"] = json!("This preview covers SSH base settings, /tmp, kernel, network, account-file ownership, sudoers file metadata, bounded NOPASSWD-tag and !authenticate scanning, four fixed system command directories, the Agent service PATH, exact /dev/shm and /tmp mount options, and Debian-family automatic-upgrade scheduling and recognized security-origin configuration evidence. Repository availability, successful upgrades, connection-specific SSH Match rules, firewall, other update mechanisms, unsupported sudo policy syntax, other users' PATH entries, and other mount contexts are still missing, so saved previews remain partial and cannot establish a full Config Check score or passing assessment.");
    result["counts_as_pass"] = json!(false);
    Ok(result)
}

pub const MAX_SAVED_RUNS: usize = 30;
const MAX_SAVED_HISTORY_BYTES: usize = 2_000_000;

/// Persist one bounded, non-passing preview and its policy identity in one
/// encrypted module-store row. A crash before this put leaves the old history.
pub fn save_preview(store: &ModuleStore<'_>, at: &str, result: Value) -> Result<Value, String> {
    let expected_checks = parse(BUILTIN_PREVIEW_YAML)?.checks.len();
    if result["policy_id"] != "symbiot-linux-preview"
        || result["coverage"] != "partial_baseline"
        || result["counts_as_pass"] != false
        || result["checks"]
            .as_array()
            .is_none_or(|rows| rows.len() != expected_checks)
        || serde_json::to_vec(&result)
            .map_err(|e| e.to_string())?
            .len()
            > MAX_POLICY_BYTES
    {
        return Err("Only the bounded, non-passing built-in preview can be saved".into());
    }
    let old = store.get("history").map_err(|e| e.to_string())?;
    let mut rows: Vec<Value> = match old.as_ref() {
        Some(history) => history["runs"]
            .as_array()
            .cloned()
            .ok_or("Saved configuration history is malformed")?,
        None => Vec::new(),
    };
    if rows.len() > MAX_SAVED_RUNS {
        return Err("Saved configuration history exceeds the retention limit".into());
    }
    let previous_id = match old.as_ref() {
        Some(history) => history["next_id"]
            .as_u64()
            .ok_or("Saved configuration history has no valid next ID")?,
        None => 0,
    };
    let next = previous_id
        .checked_add(1)
        .ok_or("Configuration run ID limit reached")?;
    let policy_digest = format!("{:x}", Sha256::digest(BUILTIN_PREVIEW_YAML.as_bytes()));
    let row = json!({"id":format!("config-{next:020}"),"observed_at":at,
        "policy_id":"symbiot-linux-preview","policy_digest":policy_digest,
        "status":"partial","coverage":"partial_baseline",
        "counts_as_pass":false,"result":result});
    rows.insert(0, row.clone());
    rows.truncate(MAX_SAVED_RUNS);
    let history = json!({"schema_version":1,"next_id":next,"runs":rows});
    if serde_json::to_vec(&history)
        .map_err(|e| e.to_string())?
        .len()
        > MAX_SAVED_HISTORY_BYTES
    {
        return Err("Saved configuration history exceeds the size limit".into());
    }
    store.put("history", &history).map_err(|e| e.to_string())?;
    Ok(row)
}

pub fn saved_runs(store: &ModuleStore<'_>) -> Result<Vec<Value>, String> {
    let Some(history) = store.get("history").map_err(|e| e.to_string())? else {
        return Ok(Vec::new());
    };
    let rows = history["runs"]
        .as_array()
        .ok_or("Saved configuration history is malformed")?;
    if rows.len() > MAX_SAVED_RUNS
        || serde_json::to_vec(&history)
            .map_err(|e| e.to_string())?
            .len()
            > MAX_SAVED_HISTORY_BYTES
    {
        return Err("Saved configuration history exceeds the retention limit".into());
    }
    Ok(rows.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distro_and_version_applicability_skips_without_scoring() {
        let root = std::env::temp_dir().join(format!(
            "symbiot-config-applicability-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc")).unwrap();
        let policy = parse(
            r#"
id: distro-check
name: Distro check
description: Fixture
applies_to:
  distros: [debian, ubuntu]
  version_prefixes: ["12"]
checks:
  - id: present
    title: Present
    why: Fixture reason
    fix: Fixture fix
    fix_technical: Fixture technical fix
    severity: 2
    condition: { type: file_exists, path: /etc/setting }
"#,
        )
        .unwrap();
        fs::write(root.join("etc/setting"), "present").unwrap();
        fs::write(
            root.join("etc/os-release"),
            "ID=debian\nVERSION_ID=\"12.9\"\n",
        )
        .unwrap();
        let applied = preview(&policy, &root);
        assert_eq!(applied["applicability"], "applicable");
        assert_eq!(applied["passed"], 1);
        fs::write(root.join("etc/os-release"), "ID=fedora\nVERSION_ID=12\n").unwrap();
        let skipped = preview(&policy, &root);
        assert_eq!(skipped["applicability"], "not_applicable");
        assert_eq!(skipped["checks"].as_array().unwrap().len(), 0);
        assert_eq!(skipped["counts_as_pass"], false);
        fs::write(root.join("etc/os-release"), "ID=debian\nVERSION_ID=123\n").unwrap();
        assert_eq!(preview(&policy, &root)["applicability"], "not_applicable");
        fs::write(root.join("etc/os-release"), "ID=debian\n").unwrap();
        assert_eq!(preview(&policy, &root)["applicability"], "unknown");
        fs::remove_file(root.join("etc/os-release")).unwrap();
        fs::create_dir_all(root.join("usr/lib")).unwrap();
        std::os::unix::fs::symlink("/outside-root", root.join("etc/os-release")).unwrap();
        fs::write(
            root.join("usr/lib/os-release"),
            "ID=ubuntu\nVERSION_ID=12\n",
        )
        .unwrap();
        assert_eq!(preview(&policy, &root)["applicability"], "applicable");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_unbounded_or_malformed_applicability() {
        let valid = r#"
id: distro-check
name: Distro check
description: Fixture
applies_to:
  distros: [debian]
checks:
  - id: present
    title: Present
    why: Fixture reason
    fix: Fixture fix
    fix_technical: Fixture technical fix
    severity: 2
    condition: { type: file_exists, path: /etc/setting }
"#;
        for invalid in ["../debian", "Debian", "", "a/b"] {
            assert!(parse(&valid.replace("[debian]", &format!("[{invalid}]"))).is_err());
        }
    }
    struct SshOutputProbe(&'static str);
    impl Probe for SshOutputProbe {
        fn service(&self, _: &str, _: &str) -> Result<bool, String> {
            Err("No service probe".into())
        }
        fn package(&self, _: &str) -> Result<bool, String> {
            Err("No package probe".into())
        }
        fn command(&self, command: &str) -> Result<String, String> {
            if command == "sshd -T" {
                Ok(self.0.into())
            } else {
                Err("No command probe".into())
            }
        }
    }
    #[test]
    fn ssh_base_checks_require_unique_effective_settings_and_never_expose_output() {
        let policy = parse(BUILTIN_PREVIEW_YAML).unwrap();
        let status = |output: &'static str, id: &str| {
            let report = preview_with_probe(&policy, Path::new("/"), &SshOutputProbe(output));
            assert!(!report.to_string().contains("passwordauthentication yes"));
            report["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == id)
                .unwrap()["status"]
                .clone()
        };
        let safe =
            "permitrootlogin no\npasswordauthentication no\nkbdinteractiveauthentication no\n";
        assert_eq!(status(safe, "ssh-base-root-login"), "passed");
        assert_eq!(status(safe, "ssh-base-password-auth"), "passed");
        assert_eq!(status(safe, "ssh-base-interactive-auth"), "passed");
        assert_eq!(status("permitrootlogin yes\npasswordauthentication yes\nkbdinteractiveauthentication yes\n", "ssh-base-root-login"), "failed");
        assert_eq!(
            status(
                "permitrootlogin no\npermitrootlogin yes\n",
                "ssh-base-root-login"
            ),
            "unknown"
        );
        assert_eq!(
            status("passwordauthentication no\n", "ssh-base-root-login"),
            "unknown"
        );
        let yaml = BUILTIN_PREVIEW_YAML.replace("setting: permitrootlogin", "setting: hostkey");
        assert!(parse(&yaml).unwrap_err().contains("allowlist"));
    }
    #[test]
    fn temporary_folder_sticky_bit_is_checked_without_reading_contents() {
        let root = std::env::temp_dir().join(format!("symbiot-config-tmp-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tmp")).unwrap();
        let policy = parse(BUILTIN_PREVIEW_YAML).unwrap();
        for (mode, expected) in [(0o1777, "passed"), (0o0777, "failed")] {
            fs::set_permissions(root.join("tmp"), fs::Permissions::from_mode(mode)).unwrap();
            let report = preview(&policy, &root);
            let check = report["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == "tmp-sticky-bit")
                .unwrap();
            assert_eq!(check["status"], expected);
            assert_eq!(report["counts_as_pass"], false);
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn file_owner_and_sudoers_mode_use_no_follow_metadata() {
        let root =
            std::env::temp_dir().join(format!("symbiot-config-owner-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc")).unwrap();
        let file = root.join("etc/sudoers");
        fs::write(&file, b"root ALL=(ALL) ALL\n").unwrap();
        let uid = file.metadata().unwrap().uid();
        let owner = Leaf::FileOwner {
            path: "/etc/sudoers".into(),
            uid,
            kind: Some(FileKind::Regular),
        };
        assert!(matches!(
            evaluate_leaf(&owner, &root, &NoHostProbe).0,
            Outcome::Passed
        ));
        let other = Leaf::FileOwner {
            path: "/etc/sudoers".into(),
            uid: uid.wrapping_add(1),
            kind: Some(FileKind::Regular),
        };
        assert!(matches!(
            evaluate_leaf(&other, &root, &NoHostProbe).0,
            Outcome::Failed
        ));
        let mode = Leaf::FileMode {
            path: "/etc/sudoers".into(),
            mode: 0,
            mask: Some(0o022),
            kind: Some(FileKind::Regular),
        };
        fs::set_permissions(&file, fs::Permissions::from_mode(0o440)).unwrap();
        assert!(matches!(
            evaluate_leaf(&mode, &root, &NoHostProbe).0,
            Outcome::Passed
        ));
        fs::set_permissions(&file, fs::Permissions::from_mode(0o462)).unwrap();
        assert!(matches!(
            evaluate_leaf(&mode, &root, &NoHostProbe).0,
            Outcome::Failed
        ));
        fs::remove_file(&file).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", &file).unwrap();
        assert!(matches!(
            evaluate_leaf(&owner, &root, &NoHostProbe).0,
            Outcome::Unknown
        ));
        fs::remove_file(&file).unwrap();
        fs::create_dir(&file).unwrap();
        assert!(matches!(
            evaluate_leaf(&owner, &root, &NoHostProbe).0,
            Outcome::Failed
        ));
        assert!(matches!(
            evaluate_leaf(&mode, &root, &NoHostProbe).0,
            Outcome::Failed
        ));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sudo_nopasswd_scan_follows_supported_includes_without_claiming_incomplete_policies() {
        let root = std::env::temp_dir().join(format!("symbiot-sudo-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc/sudoers.d")).unwrap();
        let main = root.join("etc/sudoers");
        let dropin = root.join("etc/sudoers.d/10_ops");
        let leaf = Leaf::SudoNopasswdAbsent;
        let status = || evaluate_leaf(&leaf, &root, &NoHostProbe).0;
        fs::write(
            &main,
            "root ALL=(ALL) ALL\n# old NOPASSWD: ALL\n#includedirectory is just a comment\nDefaults env_keep += \"NOPASSWD: quoted\"\n@includedir /etc/sudoers.d\n",
        )
        .unwrap();
        fs::write(&dropin, "ops ALL=(ALL) /usr/bin/systemctl\n").unwrap();
        assert!(matches!(status(), Outcome::Passed));
        fs::write(&dropin, "Defaults:ops !authenticate\n").unwrap();
        assert!(matches!(status(), Outcome::Failed));
        fs::write(
            &dropin,
            "# Defaults !authenticate\nDefaults env_keep += \"!authenticate quoted\"\n",
        )
        .unwrap();
        assert!(matches!(status(), Outcome::Passed));
        fs::write(&dropin, "ops ALL=(ALL) NOPASSWD: /usr/bin/systemctl\n").unwrap();
        assert!(matches!(status(), Outcome::Failed));
        fs::write(&dropin, "ops ALL=(ALL) /usr/bin/systemctl\n").unwrap();
        fs::write(
            &main,
            "#includedir /etc/sudoers.d\n@include missing-policy\n",
        )
        .unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(&main, "@include /etc/sudoers.%h\n").unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(&main, "@includedir /etc/sudoers.d\n").unwrap();
        fs::remove_file(&dropin).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", &dropin).unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(
            &main,
            "root ALL=(ALL) NOPASSWD: ALL\n@includedir /etc/sudoers.d\n",
        )
        .unwrap();
        assert!(matches!(status(), Outcome::Failed));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn sudo_nopasswd_scan_bounds_file_bytes_and_directory_entries() {
        let root = std::env::temp_dir().join(format!("symbiot-sudo-bounds-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc/sudoers.d")).unwrap();
        let main = root.join("etc/sudoers");
        let status = || evaluate_leaf(&Leaf::SudoNopasswdAbsent, &root, &NoHostProbe).0;
        fs::write(&main, vec![b' '; MAX_READ_BYTES as usize + 1]).unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(&main, "@includedir /etc/sudoers.d\n").unwrap();
        for index in 0..=MAX_SUDO_DIRECTORY_ENTRIES {
            fs::write(root.join(format!("etc/sudoers.d/rule{index:03}")), b"").unwrap();
        }
        assert!(matches!(status(), Outcome::Unknown));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn saved_partial_runs_survive_restart_and_keep_only_thirty() {
        use crate::store::EventStore;
        let dir = std::env::temp_dir().join(format!("symbiot-config-runs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let db = dir.join("agent.db");
        let key = "b".repeat(64);
        let result = preview_builtin().unwrap();
        let first_id;
        {
            let store = EventStore::open(&db, &key).unwrap();
            let module = store.module("config_check.runs");
            first_id = save_preview(&module, "2026-10-20T10:00:00Z", result.clone()).unwrap()["id"]
                .as_str()
                .unwrap()
                .to_string();
            assert_eq!(saved_runs(&module).unwrap()[0]["counts_as_pass"], false);
        }
        {
            let store = EventStore::open(&db, &key).unwrap();
            let module = store.module("config_check.runs");
            assert_eq!(saved_runs(&module).unwrap()[0]["id"], first_id);
            for _ in 0..31 {
                save_preview(&module, "2026-10-20T10:00:01Z", result.clone()).unwrap();
            }
            let rows = saved_runs(&module).unwrap();
            assert_eq!(rows.len(), MAX_SAVED_RUNS);
            assert!(!rows.iter().any(|row| row["id"] == first_id));
            assert!(rows.iter().all(|row| row["status"] == "partial"
                && row["coverage"] == "partial_baseline"
                && row["counts_as_pass"] == false));
            assert_eq!(rows[0]["result"]["checks"].as_array().unwrap().len(), 50);
            assert_eq!(rows[0]["policy_digest"].as_str().unwrap().len(), 64);
            module
                .put("history", &json!({"next_id":"invalid","runs":[]}))
                .unwrap();
            assert!(save_preview(&module, "2026-10-20T10:00:02Z", result).is_err());
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn added_network_and_sticky_directory_checks_are_evidence_bound() {
        let root =
            std::env::temp_dir().join(format!("symbiot-config-network-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("proc/sys/net/ipv4/conf/all")).unwrap();
        fs::create_dir_all(root.join("proc/sys/fs")).unwrap();
        fs::write(
            root.join("proc/sys/net/ipv4/conf/all/send_redirects"),
            "0\n",
        )
        .unwrap();
        fs::write(root.join("proc/sys/fs/protected_fifos"), "2\n").unwrap();
        let policy = parse(BUILTIN_PREVIEW_YAML).unwrap();
        let result = preview(&policy, &root);
        let rows = result["checks"].as_array().unwrap();
        let status = |id: &str| rows.iter().find(|row| row["id"] == id).unwrap()["status"].clone();
        assert_eq!(status("ipv4-all-send-redirects"), "passed");
        assert_eq!(status("protected-fifos"), "passed");
        assert_eq!(status("ipv6-all-source-route"), "unknown");
        fs::write(
            root.join("proc/sys/net/ipv4/conf/all/send_redirects"),
            "1\n",
        )
        .unwrap();
        fs::write(root.join("proc/sys/fs/protected_fifos"), "0\n").unwrap();
        let changed = preview(&policy, &root);
        let rows = changed["checks"].as_array().unwrap();
        assert_eq!(
            rows.iter()
                .find(|row| row["id"] == "ipv4-all-send-redirects")
                .unwrap()["status"],
            "failed"
        );
        assert_eq!(
            rows.iter()
                .find(|row| row["id"] == "protected-fifos")
                .unwrap()["status"],
            "failed"
        );
        assert_eq!(changed["counts_as_pass"], false);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn ptrace_minimum_accepts_stronger_restrictions_and_unknown_values() {
        let root =
            std::env::temp_dir().join(format!("symbiot-ptrace-minimum-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("proc/sys/kernel/yama")).unwrap();
        let policy = parse(BUILTIN_PREVIEW_YAML).unwrap();
        let path = root.join("proc/sys/kernel/yama/ptrace_scope");
        for (value, expected) in [
            ("0", "failed"),
            ("1", "passed"),
            ("2", "passed"),
            ("3", "passed"),
            ("bad", "unknown"),
        ] {
            fs::write(&path, value).unwrap();
            let result = preview(&policy, &root);
            let check = result["checks"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["id"] == "ptrace-scope")
                .unwrap();
            assert_eq!(check["status"], expected, "value={value}");
            assert_eq!(result["counts_as_pass"], false);
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn account_file_checks_accept_stricter_modes_and_flag_write_access() {
        let root =
            std::env::temp_dir().join(format!("symbiot-config-modes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc")).unwrap();
        for (name, mode) in [("passwd", 0o600), ("group", 0o666), ("shadow", 0o000)] {
            let path = root.join("etc").join(name);
            fs::write(&path, b"").unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
        }
        let result = preview(&parse(BUILTIN_PREVIEW_YAML).unwrap(), &root);
        let rows = result["checks"].as_array().unwrap();
        let status = |id: &str| rows.iter().find(|row| row["id"] == id).unwrap()["status"].clone();
        assert_eq!(status("passwd-mode"), "passed");
        assert_eq!(status("group-mode"), "failed");
        assert_eq!(status("shadow-mode"), "passed");
        let _ = fs::remove_dir_all(root);
    }
    #[test]
    fn command_directory_integrity_reports_unsafe_entries_and_unresolved_links() {
        let root = std::env::temp_dir().join(format!("symbiot-command-dir-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let directory = root.join("usr/bin");
        fs::create_dir_all(&directory).unwrap();
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
        let uid = directory.metadata().unwrap().uid();
        let command = directory.join("safe-command");
        fs::write(&command, b"fixture").unwrap();
        fs::set_permissions(&command, fs::Permissions::from_mode(0o755)).unwrap();
        let leaf = Leaf::PathDirectoryIntegrity {
            path: "/usr/bin".into(),
            uid,
        };
        let status = || evaluate_leaf(&leaf, &root, &NoHostProbe).0;
        assert!(matches!(status(), Outcome::Passed));
        fs::set_permissions(&command, fs::Permissions::from_mode(0o775)).unwrap();
        assert!(matches!(status(), Outcome::Failed));
        fs::set_permissions(&command, fs::Permissions::from_mode(0o755)).unwrap();
        std::os::unix::fs::symlink("/outside-root", directory.join("link")).unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::remove_file(directory.join("link")).unwrap();
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o777)).unwrap();
        assert!(matches!(status(), Outcome::Failed));
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(status(), Outcome::Passed));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn exact_mount_options_are_bounded_and_never_infer_a_missing_mount() {
        let root =
            std::env::temp_dir().join(format!("symbiot-mount-preview-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let proc = root.join("proc").join(std::process::id().to_string());
        fs::create_dir_all(&proc).unwrap();
        let source = proc.join("mountinfo");
        let line = "36 35 0:1 / /dev/shm rw,nosuid,nodev,noexec - tmpfs tmpfs rw\n";
        let leaf = Leaf::MountOptions {
            mountpoint: "/dev/shm".into(),
            options: vec!["nosuid".into(), "nodev".into(), "noexec".into()],
        };
        let status = || evaluate_leaf(&leaf, &root, &NoHostProbe).0;
        fs::write(&source, line).unwrap();
        assert!(matches!(status(), Outcome::Passed));
        fs::write(&source, line.replace(",noexec", "")).unwrap();
        assert!(matches!(status(), Outcome::Failed));
        fs::write(&source, format!("{line}{line}")).unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(&source, "36 35 0:1 / /tmp rw,noexec - tmpfs tmpfs rw\n").unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(&source, "malformed\n").unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        fs::write(&source, vec![b'x'; MAX_MOUNTINFO_BYTES as usize + 1]).unwrap();
        assert!(matches!(status(), Outcome::Unknown));
        assert_eq!(decode_mountpoint("/a\\040b"), Some("/a b".into()));
        assert_eq!(decode_mountpoint("/a\\999b"), None);
        let invalid =
            BUILTIN_PREVIEW_YAML.replace("options: [nodev, nosuid, noexec]", "options: [exec]");
        assert!(parse(&invalid).unwrap_err().contains("allowlist"));
        let _ = fs::remove_dir_all(root);
    }

    struct AptProbe {
        installed: bool,
        timer_active: bool,
        timer_enabled: bool,
    }
    impl Probe for AptProbe {
        fn service(&self, name: &str, state: &str) -> Result<bool, String> {
            assert_eq!(name, "apt-daily-upgrade.timer");
            assert!(matches!(state, "active" | "enabled"));
            Ok(if state == "active" {
                self.timer_active
            } else {
                self.timer_enabled
            })
        }
        fn package(&self, name: &str) -> Result<bool, String> {
            assert_eq!(name, "unattended-upgrades");
            Ok(self.installed)
        }
        fn command(&self, _: &str) -> Result<String, String> {
            Err("No command probe".into())
        }
    }
    #[test]
    fn apt_upgrade_check_is_bounded_and_unknown_when_coverage_is_incomplete() {
        let root = std::env::temp_dir().join(format!("symbiot-config-apt-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc/apt/apt.conf.d")).unwrap();
        fs::write(root.join("etc/os-release"), "ID=debian\nVERSION_ID=12\n").unwrap();
        let setting = root.join("etc/apt/apt.conf.d/20auto-upgrades");
        let result = || {
            apt_automatic_updates(
                &root,
                &AptProbe {
                    installed: true,
                    timer_active: true,
                    timer_enabled: true,
                },
            )
            .0
        };
        fs::write(&setting, "APT::Periodic::Unattended-Upgrade \"1\";\n").unwrap();
        assert!(matches!(result(), Outcome::Passed));
        for index in 0..=MAX_APT_FILES {
            fs::write(
                root.join(format!("etc/apt/apt.conf.d/ignored-{index:03}.bak")),
                "",
            )
            .unwrap();
        }
        assert!(matches!(result(), Outcome::Unknown));
        for index in 0..=MAX_APT_FILES {
            fs::remove_file(root.join(format!("etc/apt/apt.conf.d/ignored-{index:03}.bak")))
                .unwrap();
        }
        fs::write(
            root.join("etc/apt/apt.conf"),
            "APT::Periodic::Unattended-Upgrade \"0\";\n",
        )
        .unwrap();
        assert!(matches!(result(), Outcome::Failed));
        fs::remove_file(root.join("etc/apt/apt.conf")).unwrap();
        assert!(matches!(
            apt_automatic_updates(
                &root,
                &AptProbe {
                    installed: false,
                    timer_active: true,
                    timer_enabled: true
                }
            )
            .0,
            Outcome::Failed
        ));
        assert!(matches!(
            apt_automatic_updates(
                &root,
                &AptProbe {
                    installed: true,
                    timer_active: false,
                    timer_enabled: true
                }
            )
            .0,
            Outcome::Failed
        ));
        assert!(matches!(
            apt_automatic_updates(
                &root,
                &AptProbe {
                    installed: true,
                    timer_active: true,
                    timer_enabled: false
                }
            )
            .0,
            Outcome::Failed
        ));
        fs::write(&setting, "APT::Periodic::Unattended-Upgrade variable;\n").unwrap();
        assert!(matches!(result(), Outcome::Unknown));
        fs::write(
            &setting,
            "#include other.conf\nAPT::Periodic::Unattended-Upgrade \"1\";\n",
        )
        .unwrap();
        assert!(matches!(result(), Outcome::Unknown));
        fs::write(
            &setting,
            "#clear APT::Periodic::Unattended-Upgrade;\nAPT::Periodic::Unattended-Upgrade \"1\";\n",
        )
        .unwrap();
        assert!(matches!(result(), Outcome::Unknown));
        fs::remove_file(&setting).unwrap();
        fs::write(
            root.join("etc/apt/apt.conf.d/20auto-upgrades.bak"),
            "APT::Periodic::Unattended-Upgrade \"1\";\n",
        )
        .unwrap();
        assert!(matches!(result(), Outcome::Unknown));
        std::os::unix::fs::symlink("/etc/passwd", &setting).unwrap();
        assert!(matches!(result(), Outcome::Unknown));
        let debian_next = "Unattended-Upgrade::Origins-Pattern:: \"origin=Debian,codename=${distro_codename}-security,label=Debian-Security\";";
        assert!(matches!(
            apt_security_origin_allowed(&root, &OriginProbe(debian_next)).0,
            Outcome::Passed
        ));
        let wrong_key = "Unattended-Upgrade::Allowed-Origins:: \"origin=Debian,codename=${distro_codename},label=Debian-Security\";";
        assert!(matches!(
            apt_security_origin_allowed(&root, &OriginProbe(wrong_key)).0,
            Outcome::Unknown
        ));
        fs::write(root.join("etc/os-release"), "ID=fedora\nVERSION_ID=41\n").unwrap();
        assert!(matches!(result(), Outcome::Unknown));
        let _ = fs::remove_dir_all(root);
    }

    struct OriginProbe(&'static str);
    impl Probe for OriginProbe {
        fn service(&self, _: &str, _: &str) -> Result<bool, String> {
            Err("No service probe".into())
        }
        fn package(&self, _: &str) -> Result<bool, String> {
            Err("No package probe".into())
        }
        fn command(&self, command: &str) -> Result<String, String> {
            assert_eq!(command, "apt-config dump");
            Ok(self.0.into())
        }
    }

    #[test]
    fn apt_security_origin_requires_a_recognized_effective_pattern() {
        let root =
            std::env::temp_dir().join(format!("symbiot-config-apt-origin-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc")).unwrap();
        fs::write(root.join("etc/os-release"), "ID=ubuntu\nVERSION_ID=24.04\n").unwrap();
        let ordinary = "Unattended-Upgrade::Allowed-Origins \"\";\nUnattended-Upgrade::Allowed-Origins:: \"${distro_id}:${distro_codename}\";";
        let security =
            "Unattended-Upgrade::Allowed-Origins:: \"${distro_id}:${distro_codename}-security\";";
        assert!(matches!(
            apt_security_origin_allowed(&root, &OriginProbe(ordinary)).0,
            Outcome::Unknown
        ));
        assert!(matches!(
            apt_security_origin_allowed(&root, &OriginProbe(security)).0,
            Outcome::Passed
        ));
        assert!(matches!(
            apt_security_origin_allowed(
                &root,
                &OriginProbe("Unattended-Upgrade::Allowed-Origins:: broken;")
            )
            .0,
            Outcome::Unknown
        ));
        fs::write(root.join("etc/os-release"), "ID=debian\nVERSION_ID=12\n").unwrap();
        let debian = "Unattended-Upgrade::Origins-Pattern:: \"origin=Debian,codename=${distro_codename},label=Debian-Security\";";
        assert!(matches!(
            apt_security_origin_allowed(&root, &OriginProbe(debian)).0,
            Outcome::Passed
        ));
        fs::write(root.join("etc/os-release"), "ID=fedora\nVERSION_ID=41\n").unwrap();
        assert!(matches!(
            apt_security_origin_allowed(&root, &OriginProbe(security)).0,
            Outcome::Unknown
        ));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn agent_path_scan_is_bounded_and_never_follows_unknown_entries() {
        let root = std::env::temp_dir().join(format!("symbiot-config-path-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("safe")).unwrap();
        fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
        fs::create_dir_all(root.join("unsafe")).unwrap();
        fs::set_permissions(root.join("safe"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(root.join("safe/tool"), "tool").unwrap();
        fs::set_permissions(root.join("safe/tool"), fs::Permissions::from_mode(0o644)).unwrap();
        let uid = unsafe { libc::geteuid() };
        assert!(matches!(
            agent_path_integrity(&root, "/safe", uid).0,
            Outcome::Passed
        ));
        fs::set_permissions(root.join("unsafe"), fs::Permissions::from_mode(0o777)).unwrap();
        assert!(matches!(
            agent_path_integrity(&root, "/safe:/unsafe", uid).0,
            Outcome::Failed
        ));
        fs::create_dir_all(root.join("writable-parent/child")).unwrap();
        fs::set_permissions(
            root.join("writable-parent"),
            fs::Permissions::from_mode(0o777),
        )
        .unwrap();
        fs::set_permissions(
            root.join("writable-parent/child"),
            fs::Permissions::from_mode(0o755),
        )
        .unwrap();
        assert!(matches!(
            agent_path_integrity(&root, "/writable-parent/child", uid).0,
            Outcome::Failed
        ));
        std::os::unix::fs::symlink("/safe", root.join("linked-parent")).unwrap();
        assert!(matches!(
            agent_path_integrity(&root, "/linked-parent", uid).0,
            Outcome::Unknown
        ));
        std::os::unix::fs::symlink("/etc/passwd", root.join("safe/link")).unwrap();
        assert!(matches!(
            agent_path_integrity(&root, "/safe", uid).0,
            Outcome::Unknown
        ));
        for path in ["", ".:/safe", ":/safe", "/safe:", "/safe/../unsafe", "/"] {
            assert!(matches!(
                agent_path_integrity(&root, path, uid).0,
                Outcome::Unknown
            ));
        }
        let too_many = vec!["/safe"; MAX_AGENT_PATH_DIRS + 1].join(":");
        assert!(matches!(
            agent_path_integrity(&root, &too_many, uid).0,
            Outcome::Unknown
        ));
        assert!(matches!(
            agent_path_integrity(&root, &"a".repeat(MAX_AGENT_PATH_BYTES + 1), uid).0,
            Outcome::Unknown
        ));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn builtin_subset_is_valid_and_never_reports_a_full_score() {
        let policy = parse(BUILTIN_PREVIEW_YAML).unwrap();
        assert_eq!(policy.checks.len(), 50);
        let result = preview_builtin().unwrap();
        assert_eq!(result["checks"].as_array().unwrap().len(), 50);
        assert_eq!(result["coverage"], "partial_baseline");
        assert_eq!(result["counts_as_pass"], false);
        assert_eq!(result["minimum_full_baseline_checks"], 30);
    }
    #[test]
    fn fixture_root_evaluates_files_modes_sysctl_and_combinations_without_values() {
        let root =
            std::env::temp_dir().join(format!("symbiot-config-check-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc")).unwrap();
        fs::create_dir_all(root.join("proc/sys/kernel")).unwrap();
        fs::write(root.join("etc/setting"), "PermitRootLogin no\n").unwrap();
        fs::write(root.join("proc/sys/kernel/randomize_va_space"), "2\n").unwrap();
        fs::set_permissions(root.join("etc/setting"), fs::Permissions::from_mode(0o640)).unwrap();
        let yaml = r#"
id: fixture
name: Fixture policy
description: Local fixture
checks:
  - id: ssh-root
    title: Root SSH login
    why: Root login increases exposure.
    fix: Disable it.
    fix_technical: Set PermitRootLogin no.
    severity: 4
    condition:
      all:
        - { type: file_exists, path: /etc/setting }
        - { type: file_mode, path: /etc/setting, mode: 416 }
        - { type: file_contains, path: /etc/setting, pattern: "PermitRootLogin no" }
  - id: aslr
    title: Kernel ASLR
    why: Randomization helps.
    fix: Enable ASLR.
    fix_technical: Set kernel.randomize_va_space=2.
    severity: 3
    condition: { type: sysctl, key: kernel.randomize_va_space, value: "2" }
  - id: missing
    title: Missing file
    why: A required file is absent.
    fix: Create it.
    fix_technical: Create /etc/missing.
    severity: 2
    condition: { type: file_exists, path: /etc/missing }
"#;
        let policy = parse(yaml).unwrap();
        let result = preview(&policy, &root);
        assert_eq!(result["passed"], 2);
        assert_eq!(result["failed"], 1);
        assert_eq!(result["unknown"], 0);
        assert_eq!(result["counts_as_pass"], false);
        assert!(!result.to_string().contains("PermitRootLogin no\n"));
        let _ = fs::remove_dir_all(root);
    }
    struct FixtureProbe;
    impl Probe for FixtureProbe {
        fn service(&self, name: &str, _: &str) -> Result<bool, String> {
            match name {
                "enabled.service" => Ok(true),
                "stopped.service" => Ok(false),
                _ => Err("Service state is unavailable".into()),
            }
        }
        fn package(&self, name: &str) -> Result<bool, String> {
            Ok(name == "installed-package")
        }
        fn command(&self, command: &str) -> Result<String, String> {
            if command == "uname -r" {
                Ok("6.1.0-test".into())
            } else {
                Err("Command output is unavailable".into())
            }
        }
    }
    #[test]
    fn fixture_probe_evaluates_service_package_and_allowlisted_command() {
        let yaml = r#"
id: probes
name: Probe policy
description: Safe read-only probes
checks:
  - id: service
    title: Service
    why: Service state
    fix: Start it
    fix_technical: Enable service
    severity: 3
    condition: { type: service_state, name: enabled.service, state: active }
  - id: package
    title: Package
    why: Package state
    fix: Install it
    fix_technical: Install package
    severity: 3
    condition: { type: package_installed, name: missing-package }
  - id: command
    title: Kernel
    why: Kernel version
    fix: Update it
    fix_technical: Update kernel
    severity: 3
    condition: { type: command_output, command: uname -r, pattern: '^6\.1\.' }
  - id: unavailable
    title: Unavailable
    why: State unavailable
    fix: Check service
    fix_technical: Inspect service
    severity: 3
    condition: { type: service_state, name: absent.service, state: active }
"#;
        let policy = parse(yaml).unwrap();
        let result = preview_with_probe(&policy, Path::new("/"), &FixtureProbe);
        assert_eq!(result["passed"], 2);
        assert_eq!(result["failed"], 1);
        assert_eq!(result["unknown"], 1);
        assert_eq!(result["counts_as_pass"], false);
        assert!(!result.to_string().contains("6.1.0-test"));
        let fixture = preview(&policy, Path::new("/tmp/config-fixture"));
        assert_eq!(fixture["unknown"], 4);
    }
    #[test]
    fn rejects_unsafe_policies_and_reports_unknown_for_symlinked_sources() {
        let base = r#"
id: fixture
name: Fixture policy
description: Local fixture
checks:
  - id: check
    title: Check
    why: Why
    fix: Fix
    fix_technical: Technical fix
    severity: 3
    condition: { type: file_exists, path: /etc/setting }
"#;
        assert!(parse(&base.replace("/etc/setting", "/etc/../secret")).is_err());
        let command = base.replace(
            "type: file_exists, path: /etc/setting",
            "type: command_output, command: 'sh -c id', pattern: .",
        );
        assert!(parse(&command).unwrap_err().contains("allowlist"));
        let root =
            std::env::temp_dir().join(format!("symbiot-config-check-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("etc")).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", root.join("etc/setting")).unwrap();
        let result = preview(&parse(base).unwrap(), &root);
        assert_eq!(result["checks"][0]["status"], "unknown");
        assert_eq!(result["counts_as_pass"], false);
        let _ = fs::remove_dir_all(root);
    }
}
