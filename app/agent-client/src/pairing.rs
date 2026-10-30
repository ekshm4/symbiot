//! Discovery and pairing — `02-backend/01-agent-connections/
//! agent-discovery-and-pairing`.
//!
//! How a machine gets into the App's list. Three things carry the weight:
//! the local Agent is found rather than configured, a wrong permission
//! produces the fix rather than a failure, and the fingerprint is shown to
//! the user BEFORE anything is saved — because a pairing that trusts
//! whatever answered is a pairing that can be answered by anyone.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Behaviour 1's well-known socket.
pub const LOCAL_SOCKET: &str = "/run/symbiot/symbiotd.sock";
/// Behaviour 4: how much of the fingerprint the user is asked to check.
pub const FINGERPRINT_SHOWN: usize = 16;
/// Behaviour 5's lockout, from `auth-and-pairing.md`.
pub const MAX_CODE_ATTEMPTS: u32 = 5;

/// What discovery found about the local machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalAgent {
    /// Behaviour 1: present and usable, so it is added without asking.
    Found { socket: PathBuf },
    /// Behaviour 1: present but we cannot open it. This is the common case
    /// on a fresh install and it is NOT an error state — it is a group the
    /// user has not joined yet.
    PermissionDenied { socket: PathBuf, fix: String },
    /// Behaviour 2: no Agent here. The App still opens.
    Absent { install_hint: String },
}

impl LocalAgent {
    /// Behaviour 1: added automatically, with no dialog, when it is usable.
    pub fn auto_add(&self) -> bool {
        matches!(self, LocalAgent::Found { .. })
    }

    /// Behaviour 2: the App opens either way. Discovery never blocks
    /// startup, because a user with no Agent still needs the window to read
    /// the instructions in.
    pub fn blocks_startup(&self) -> bool {
        false
    }
}

/// Behaviours 1 and 2. `exists` and `accessible` are passed in rather than
/// probed, so both branches are testable without a socket.
pub fn discover_local(socket: &Path, exists: bool, accessible: bool) -> LocalAgent {
    match (exists, accessible) {
        (true, true) => LocalAgent::Found { socket: socket.to_path_buf() },
        (true, false) => LocalAgent::PermissionDenied {
            socket: socket.to_path_buf(),
            // The exact two commands, in order, including the part people
            // miss: group membership is read at login, so without the
            // re-login the fix looks like it did not work.
            fix: "Add yourself to the symbiot group:\n  \
                  sudo usermod -aG symbiot $USER\n\
                  then log out and back in — group membership is only read at login."
                .to_string(),
        },
        // Behaviour 2: a link to the installer, not an error.
        (false, _) => LocalAgent::Absent {
            install_hint: "No Symbiot Agent on this machine yet. \
                           Install it with: sudo apt install ./symbiot_0.1.0_amd64.deb \
                           — see docs/install.md."
                .to_string(),
        },
    }
}

/// Behaviour 3's form. Parsed before anything is generated, so a typo costs
/// nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddMachine {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub code: String,
}

/// The default port, so `host` alone works.
pub const DEFAULT_PORT: u16 = 8787;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PairError {
    /// Behaviour 5.
    WrongCode { attempts_left: u32 },
    LockedOut { seconds: u64 },
    Unreachable { host: String },
    CertificateMismatch { expected: String, got: String },
    InvalidForm(String),
}

impl PairError {
    pub fn code(&self) -> &'static str {
        match self {
            PairError::WrongCode { .. } => "WRONG_CODE",
            PairError::LockedOut { .. } => "RATE_LIMITED",
            PairError::Unreachable { .. } => "UNAVAILABLE",
            PairError::CertificateMismatch { .. } => "CERT_MISMATCH",
            PairError::InvalidForm(_) => "INVALID_ARGS",
        }
    }

    /// Behaviour 5: each error has a plain message AND a next step. An error
    /// with no next step leaves the user guessing which of several things
    /// went wrong.
    pub fn next_step(&self) -> &'static str {
        match self {
            PairError::WrongCode { .. } => {
                "Run `symbiot pair` on that machine again and type the new code."
            }
            PairError::LockedOut { .. } => {
                "Wait for the lockout to pass, then run `symbiot pair` again for a fresh code."
            }
            PairError::Unreachable { .. } => {
                "Check the address, and that symbiotd is running and reachable on that port."
            }
            PairError::CertificateMismatch { .. } => {
                "Do not continue. The machine answering is not the one you paired with \
                 before. Remove it and pair again only if you expected it to be reinstalled."
            }
            PairError::InvalidForm(_) => "Check the name, address and code and try again.",
        }
    }
}

impl std::fmt::Display for PairError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PairError::WrongCode { attempts_left } => write!(
                f,
                "That pairing code is not right. {attempts_left} \
                 attempt{} left before the code is locked.",
                if *attempts_left == 1 { "" } else { "s" }
            ),
            PairError::LockedOut { seconds } => write!(
                f,
                "Too many wrong codes. Pairing is locked for {seconds} seconds."
            ),
            PairError::Unreachable { host } => {
                write!(f, "Cannot reach {host}.")
            }
            PairError::CertificateMismatch { expected, got } => write!(
                f,
                "This machine's identity has changed. It was {expected} and is now {got}."
            ),
            PairError::InvalidForm(m) => write!(f, "{m}"),
        }
    }
}

/// Behaviour 3: parse the form. `host` or `host:port`, and IPv6 in brackets.
pub fn parse_add(name: &str, address: &str, code: &str) -> Result<AddMachine, PairError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(PairError::InvalidForm("Give the machine a name.".into()));
    }
    let address = address.trim();
    if address.is_empty() {
        return Err(PairError::InvalidForm("Give the machine's address.".into()));
    }
    // A v6 literal must be bracketed to be distinguishable from host:port,
    // because `::1:8787` is ambiguous and guessing would connect somewhere
    // the user did not mean.
    let (host, port) = if let Some(rest) = address.strip_prefix('[') {
        let (h, tail) = rest
            .split_once(']')
            .ok_or_else(|| PairError::InvalidForm(
                "An IPv6 address needs brackets, like [2001:db8::1]:8787.".into(),
            ))?;
        let p = match tail.strip_prefix(':') {
            Some(p) => p.parse().map_err(|_| {
                PairError::InvalidForm(format!("\"{p}\" is not a port number."))
            })?,
            None => DEFAULT_PORT,
        };
        (h.to_string(), p)
    } else {
        match address.rsplit_once(':') {
            // Only split when what follows is actually a port; an unbracketed
            // v6 address has several colons and no port.
            Some((h, p)) if !h.contains(':') && !p.is_empty() => (
                h.to_string(),
                p.parse().map_err(|_| {
                    PairError::InvalidForm(format!("\"{p}\" is not a port number."))
                })?,
            ),
            _ => (address.to_string(), DEFAULT_PORT),
        }
    };
    if host.is_empty() {
        return Err(PairError::InvalidForm("Give the machine's address.".into()));
    }

    let code = code.trim().replace([' ', '-'], "");
    if code.is_empty() {
        return Err(PairError::InvalidForm(
            "Run `symbiot pair` on that machine and type the code it shows.".into(),
        ));
    }
    if !code.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err(PairError::InvalidForm(
            "A pairing code is letters and digits only.".into(),
        ));
    }
    Ok(AddMachine { name: name.to_string(), host, port, code })
}

/// Behaviour 4: the first 16 hex characters, grouped so a human can read
/// them off a terminal without losing their place.
pub fn fingerprint_short(full: &str) -> String {
    let hex: String = full
        .chars()
        .filter(|c| c.is_ascii_hexdigit())
        .take(FINGERPRINT_SHOWN)
        .flat_map(|c| c.to_lowercase())
        .collect();
    hex.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Behaviour 4: the check happens BEFORE the machine is saved.
///
/// A pairing that trusts whatever answered is a pairing that can be answered
/// by anyone, so this is a step the user takes, not a value the App compares
/// for them — the App has nothing to compare it against on a first pairing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FingerprintCheck {
    pub show: String,
    pub prompt: String,
    /// Nothing is written until this is true.
    pub confirmed: bool,
}

pub fn fingerprint_check(full: &str) -> FingerprintCheck {
    FingerprintCheck {
        show: fingerprint_short(full),
        prompt: "Check this matches what `symbiot pair` printed on that machine. \
                 If it does not, stop — something else answered."
            .to_string(),
        confirmed: false,
    }
}

/// Behaviour 4: refuse to finish while the fingerprint is unconfirmed.
pub fn may_save(check: &FingerprintCheck) -> bool {
    check.confirmed
}

/// Behaviour 5's lockout, as a pure function of the attempt count.
pub fn attempt_result(failed_attempts: u32, lockout_secs: u64) -> PairError {
    if failed_attempts >= MAX_CODE_ATTEMPTS {
        PairError::LockedOut { seconds: lockout_secs }
    } else {
        PairError::WrongCode {
            attempts_left: MAX_CODE_ATTEMPTS - failed_attempts,
        }
    }
}

/// Behaviour 6: what removing a machine must delete.
///
/// Both halves, always. Leaving the key behind means a removed machine can
/// still be authenticated to; leaving the entry behind means the App keeps
/// trying to reach something the user removed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removal {
    pub agent_id: String,
    pub keyring_refs: Vec<String>,
    pub config_entry_removed: bool,
}

pub fn remove_machine(agent_id: &str, agents_toml: &str) -> (Removal, String) {
    let refs = vec![
        format!("symbiot/agent/{agent_id}/client-key"),
        format!("symbiot/agent/{agent_id}/client-cert"),
    ];
    // Drop the `[[agents]]` block whose id matches, keeping the rest
    // byte-for-byte: rewriting the whole file would lose any comment or
    // setting this code does not know about.
    let mut out = String::new();
    let mut skipping = false;
    let mut removed = false;
    for block in agents_toml.split_inclusive('\n') {
        let t = block.trim();
        if t == "[[agents]]" {
            skipping = false;
            // Look ahead is not possible here, so buffer the header and
            // decide when the id arrives.
            out.push_str(block);
            continue;
        }
        if t.starts_with("id =") {
            let is_target = t.contains(&format!("\"{agent_id}\""));
            if is_target {
                // Remove the header we just wrote, and skip to the next
                // block.
                let header = "[[agents]]";
                if let Some(i) = out.rfind(header) {
                    out.truncate(i);
                }
                skipping = true;
                removed = true;
                continue;
            }
        }
        if skipping {
            if t.starts_with('[') {
                skipping = false;
                out.push_str(block);
            }
            continue;
        }
        out.push_str(block);
    }
    (
        Removal { agent_id: agent_id.to_string(), keyring_refs: refs, config_entry_removed: removed },
        out,
    )
}

/// Behaviour 3: `agents.toml` is where a paired machine lives.
pub fn agents_toml_entry(m: &AddMachine, agent_id: &str, fingerprint: &str) -> String {
    format!(
        "[[agents]]\nid = \"{agent_id}\"\nname = \"{}\"\nhost = \"{}\"\nport = {}\n\
         fingerprint = \"{fingerprint}\"\nclient_key_ref = \"symbiot/agent/{agent_id}/client-key\"\n",
        m.name, m.host, m.port
    )
}

/// agent-client behaviour 3: `confirm` always sends actor `human`.
pub fn confirm_actor() -> &'static str {
    "human"
}

pub fn confirm_payload(plan: &str, step: Option<&str>) -> Value {
    json!({"plan": plan, "step": step, "actor": confirm_actor()})
}
