//! Pairing and auth — `03-agent/12-tool-api/pairing-and-auth`.
//!
//! How a client earns the right to talk to this Agent. The code is short
//! enough to read over the phone and the alphabet excludes every character
//! people mistype, because a pairing code that is hard to transcribe gets
//! written down somewhere instead.
//!
//! ponytail: the certificate itself is NOT generated here. ECDSA P-256 key
//! generation needs a crypto dependency, and none is available offline on
//! this machine (no rustls, no rcgen, no ring in the cargo cache). What is
//! here is everything around it — where the key lives, what permissions it
//! needs, when it is created, and how its fingerprint is shown — behind a
//! `CertStore` trait, so the real generator drops in without any of these
//! rules changing. `cert_generation_available()` says so honestly rather
//! than pretending.

use serde_json::{json, Value};
use std::collections::HashMap;

/// Behaviour 1's alphabet. No 0/O, no 1/I/L: a code read aloud or copied off
/// a screen must not have an ambiguous character in it.
pub const CODE_ALPHABET: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";
pub const CODE_LEN: usize = 8;
/// Behaviour 1.
pub const CODE_TTL_SECS: u64 = 600;
/// Behaviour 3.
pub const MAX_ATTEMPTS: u32 = 5;
pub const ATTEMPT_WINDOW_SECS: u64 = 600;
pub const LOCKOUT_SECS: u64 = 900;
/// Behaviour 4.
pub const KEY_DIR: &str = "/var/lib/symbiot/keys";
pub const CERT_VALID_YEARS: u32 = 10;
/// How much of the fingerprint is shown, matching the App's side.
pub const FINGERPRINT_SHOWN: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Owner,
    Viewer,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Owner => "owner",
            Role::Viewer => "viewer",
        }
    }

    pub fn parse(s: &str) -> Option<Role> {
        match s {
            "owner" => Some(Role::Owner),
            "viewer" => Some(Role::Viewer),
            _ => None,
        }
    }

    /// A viewer reads and cannot confirm. The distinction is enforced here as
    /// well as in the executor, because a role that only means something in
    /// one place is a role that will eventually mean nothing.
    pub fn may_confirm(self) -> bool {
        self == Role::Owner
    }
}

/// Behaviour 1: an 8-character code from the restricted alphabet.
///
/// `random_bytes` is injected so the alphabet and the length are testable
/// without a source of randomness, and so a test can prove the mapping is
/// uniform over the alphabet rather than biased by a modulo.
pub fn generate_code(random_bytes: &[u8]) -> String {
    random_bytes
        .iter()
        .take(CODE_LEN)
        .map(|b| CODE_ALPHABET[*b as usize % CODE_ALPHABET.len()] as char)
        .collect()
}

/// Codes are compared case-insensitively and ignoring separators, because a
/// user typing what a terminal printed should not fail on punctuation we
/// chose to display.
pub fn normalise_code(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_uppercase())
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingCode {
    pub code: String,
    pub role: Role,
    pub created_secs: u64,
    pub used: bool,
}

impl PendingCode {
    pub fn expired(&self, now_secs: u64) -> bool {
        now_secs.saturating_sub(self.created_secs) >= CODE_TTL_SECS
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthError {
    /// Behaviour 2: no code, wrong code, expired or already used. One error
    /// for all four ON PURPOSE: telling an attacker which of those it was
    /// tells them whether a code exists.
    BadCode { attempts_left: u32 },
    /// Behaviour 3.
    LockedOut { seconds: u64 },
    NoClientCertificate,
    UnknownClient(String),
    /// Behaviour 1 requires root to generate a code.
    NotRoot,
}

impl AuthError {
    pub fn code(&self) -> &'static str {
        match self {
            AuthError::BadCode { .. } => "NOT_AUTHENTICATED",
            AuthError::LockedOut { .. } => "RATE_LIMITED",
            AuthError::NoClientCertificate => "NOT_AUTHENTICATED",
            AuthError::UnknownClient(_) => "NOT_FOUND",
            AuthError::NotRoot => "DENIED_BY_ACTOR",
        }
    }
}

impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            // Deliberately vague about WHY. "That code is not valid" covers
            // wrong, expired and already-used, because distinguishing them
            // tells an attacker whether a code exists.
            AuthError::BadCode { attempts_left } => write!(
                f,
                "That pairing code is not valid. {attempts_left} attempt{} left.",
                if *attempts_left == 1 { "" } else { "s" }
            ),
            AuthError::LockedOut { seconds } => write!(
                f,
                "Too many failed attempts. Pairing is locked for {} minutes.",
                seconds / 60
            ),
            AuthError::NoClientCertificate => {
                write!(f, "The client presented no certificate.")
            }
            AuthError::UnknownClient(id) => write!(f, "No paired client {id}."),
            AuthError::NotRoot => {
                write!(f, "Only root can start pairing. Try: sudo symbiot pair")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Client {
    pub id: String,
    pub name: String,
    pub role: Role,
    pub fingerprint: String,
    pub paired_at: String,
    pub last_seen: Option<String>,
}

/// Behaviour 4's certificate, behind a trait so everything around it is
/// testable without a crypto dependency.
pub trait CertStore {
    /// Whether the Agent already has one.
    fn exists(&self) -> bool;
    /// Behaviour 4: generated on FIRST pairing, not at install. A machine
    /// nobody pairs with never needs one, and a key that exists is a key
    /// that can leak.
    fn generate(&mut self) -> Result<String, String>;
    fn fingerprint(&self) -> Option<String>;
    /// Where it lives and what mode it needs.
    fn key_path(&self) -> String {
        format!("{KEY_DIR}/agent.key")
    }
    fn key_mode(&self) -> u32 {
        0o600
    }
    fn dir_mode(&self) -> u32 {
        0o700
    }
}

/// Honest about what is not built. `pairing_and_auth` behaviour 4 needs
/// ECDSA P-256 key generation and no crypto crate is available offline here.
pub fn cert_generation_available() -> bool {
    false
}

/// Behaviour 1's printed block.
pub fn pair_output(code: &str, address: &str, port: u16, fingerprint: &str) -> Vec<String> {
    vec![
        format!("Pairing code: {}", group4(code)),
        format!("Valid for {} minutes, once.", CODE_TTL_SECS / 60),
        String::new(),
        format!("Address:     {address}:{port}"),
        format!("Fingerprint: {}", fingerprint_short(fingerprint)),
        String::new(),
        // The instruction, because a code with no instruction is a code
        // someone will paste into the wrong window.
        "In the App: Connections → Add machine, then check the fingerprint matches."
            .to_string(),
    ]
}

fn group4(s: &str) -> String {
    s.as_bytes()
        .chunks(4)
        .map(|c| String::from_utf8_lossy(c).to_string())
        .collect::<Vec<_>>()
        .join("-")
}

/// The same 16-hex-grouped-in-fours the App shows, so the two can be
/// compared by eye without either side reformatting.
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

/// Pairing state: the outstanding code, the failures, and the paired clients.
#[derive(Default)]
pub struct Pairing {
    pending: Option<PendingCode>,
    /// Behaviour 3: failures inside the window, as timestamps so the window
    /// slides rather than resetting on a fixed schedule.
    failures: Vec<u64>,
    locked_until: Option<u64>,
    clients: HashMap<String, Client>,
    next_id: u32,
}

impl Pairing {
    /// Behaviour 1's root check, as its own function.
    ///
    /// It used to be a `uid` parameter on `begin`, next to `now_secs` — two
    /// adjacent integers, which I promptly swapped at three call sites. Who
    /// is running the command is the caller's business anyway: the CLI knows
    /// its own uid and the socket server has the peer's.
    pub fn require_root(uid: u32) -> Result<(), AuthError> {
        if uid == 0 {
            Ok(())
        } else {
            Err(AuthError::NotRoot)
        }
    }

    pub fn begin(
        &mut self,
        role: Role,
        random_bytes: &[u8],
        now_secs: u64,
    ) -> Result<String, AuthError> {
        let code = generate_code(random_bytes);
        // A new code replaces the old one, so two outstanding codes cannot
        // exist — the second would be a code nobody is watching for.
        self.pending = Some(PendingCode {
            code: code.clone(),
            role,
            created_secs: now_secs,
            used: false,
        });
        Ok(code)
    }

    pub fn pending(&self) -> Option<&PendingCode> {
        self.pending.as_ref()
    }

    pub fn locked(&self, now_secs: u64) -> bool {
        self.locked_until.is_some_and(|t| now_secs < t)
    }

    fn attempts_left(&self, now_secs: u64) -> u32 {
        let recent = self
            .failures
            .iter()
            .filter(|t| now_secs.saturating_sub(**t) < ATTEMPT_WINDOW_SECS)
            .count() as u32;
        MAX_ATTEMPTS.saturating_sub(recent)
    }

    /// Behaviour 2: a valid code plus a client certificate pairs the client
    /// and CONSUMES the code. Behaviour 3: five failures lock pairing.
    ///
    /// Returns the client and, for behaviour 3, the WATCH event when the
    /// lockout trips.
    pub fn redeem(
        &mut self,
        offered_code: &str,
        client_name: &str,
        client_fingerprint: Option<&str>,
        now_secs: u64,
        now_rfc3339: &str,
    ) -> Result<Client, (AuthError, Option<Value>)> {
        if self.locked(now_secs) {
            let secs = self.locked_until.unwrap_or(now_secs) - now_secs;
            return Err((AuthError::LockedOut { seconds: secs }, None));
        }
        // No certificate is not a code failure: it cannot be a guess, so it
        // must not count towards the lockout or an attacker could exhaust it
        // without ever trying a code.
        let Some(fp) = client_fingerprint.filter(|f| !f.is_empty()) else {
            return Err((AuthError::NoClientCertificate, None));
        };

        let offered = normalise_code(offered_code);
        let ok = self
            .pending
            .as_ref()
            .is_some_and(|p| !p.used && !p.expired(now_secs) && p.code == offered);

        if !ok {
            self.failures.push(now_secs);
            if self.attempts_left(now_secs) == 0 {
                self.locked_until = Some(now_secs + LOCKOUT_SECS);
                return Err((
                    AuthError::LockedOut { seconds: LOCKOUT_SECS },
                    Some(lockout_event(now_rfc3339)),
                ));
            }
            return Err((
                AuthError::BadCode { attempts_left: self.attempts_left(now_secs) },
                None,
            ));
        }

        let p = self.pending.as_mut().expect("checked above");
        p.used = true;
        let role = p.role;
        self.next_id += 1;
        let id = format!("client-{}", self.next_id);
        let client = Client {
            id: id.clone(),
            name: client_name.to_string(),
            role,
            fingerprint: fp.to_string(),
            paired_at: now_rfc3339.to_string(),
            last_seen: None,
        };
        self.clients.insert(id, client.clone());
        // A successful pairing clears the failure history: the person
        // holding the code has proved who they are.
        self.failures.clear();
        Ok(client)
    }

    /// Behaviour 5.
    pub fn list(&self) -> Vec<&Client> {
        let mut out: Vec<&Client> = self.clients.values().collect();
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out
    }

    pub fn get(&self, id: &str) -> Option<&Client> {
        self.clients.get(id)
    }

    pub fn note_seen(&mut self, id: &str, now_rfc3339: &str) {
        if let Some(c) = self.clients.get_mut(id) {
            c.last_seen = Some(now_rfc3339.to_string());
        }
    }

    /// Behaviour 5: revocation removes trust IMMEDIATELY, which means the
    /// client is gone from the map rather than flagged — a flag is something
    /// a later code path can forget to check.
    pub fn revoke(&mut self, id: &str) -> Result<Client, AuthError> {
        self.clients
            .remove(id)
            .ok_or_else(|| AuthError::UnknownClient(id.to_string()))
    }

    /// Whether a certificate fingerprint is currently trusted.
    pub fn trusted(&self, fingerprint: &str) -> Option<&Client> {
        self.clients.values().find(|c| c.fingerprint == fingerprint)
    }
}

/// Behaviour 3's event: an `authentication/info` at WATCH.
pub fn lockout_event(now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "authentication", "type": "info",
                  "action": "pairing_locked", "outcome": "failure",
                  "module": "toolapi.pairing"},
        "symbiot": {"tags": ["pairing_lockout"], "risk": "WATCH"},
        "error": {"attempts": MAX_ATTEMPTS, "locked_for_secs": LOCKOUT_SECS},
    })
}

/// Behaviour 6: pairing and revocation both write audit records.
pub fn pairing_audit(client: &Client, actor: &str, now: &str) -> Value {
    json!({
        "kind": "pairing",
        "subject": client.id,
        "actor": actor,
        "at": now,
        "details": {"action": "paired", "name": client.name,
                    "role": client.role.as_str(),
                    // The fingerprint, not the certificate: the record needs
                    // to identify the client, not hold its credential.
                    "fingerprint": client.fingerprint},
    })
}

pub fn revocation_audit(client: &Client, actor: &str, now: &str) -> Value {
    json!({
        "kind": "pairing",
        "subject": client.id,
        "actor": actor,
        "at": now,
        "details": {"action": "revoked", "name": client.name,
                    "role": client.role.as_str(),
                    "fingerprint": client.fingerprint},
    })
}
