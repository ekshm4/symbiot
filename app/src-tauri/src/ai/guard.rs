//! Privacy guard — `02-backend/02-ai-engine/privacy-guard`.
//!
//! P1 is local-first and P6 is redact-before-write. A cloud model is the one
//! place in Symbiot where data leaves the machine, so everything on that path
//! goes through here first.
//!
//! ponytail: the secret classes are duplicated from the Agent's
//! `redact.rs` rather than imported. Depending on `symbiotd` would pull
//! rusqlite + bundled SQLCipher into the App's build for a string scan. The
//! duplication is guarded: `class_lists_match_the_agent` reads the Agent's
//! source and fails if a class is added there and not here, so they cannot
//! drift silently. Replace this with a shared crate if a third consumer
//! appears.

use serde::{Deserialize, Serialize};

pub const MASK: &str = "••• redacted •••";
pub const HOST_MASK: &str = "<host>";
pub const USER_MASK: &str = "<user>";
pub const IP_MASK: &str = "<private-ip>";

/// Matches `agent/symbiotd/src/redact.rs` SECRET_NAME_PARTS.
pub const SECRET_NAME_PARTS: [&str; 7] = [
    "SECRET", "TOKEN", "PASSWORD", "PASSWD", "API_KEY", "PRIVATE", "CREDENTIAL",
];

/// Matches the Agent's PREFIXES.
pub const PREFIXES: [(&str, &str); 9] = [
    ("AKIA", "aws_access_key_id"),
    ("ASIA", "aws_access_key_id"),
    ("ghp_", "github_token"),
    ("gho_", "github_token"),
    ("ghs_", "github_token"),
    ("glpat-", "gitlab_token"),
    ("sk_live_", "stripe_live_key"),
    ("xoxb-", "slack_token"),
    ("xoxp-", "slack_token"),
];

/// Matches the Agent's SECRET_HEADERS.
pub const SECRET_HEADERS: [&str; 6] = [
    "Authorization",
    "Proxy-Authorization",
    "Cookie",
    "Set-Cookie",
    "X-Api-Key",
    "X-Auth-Token",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Redaction {
    /// What class it was, never the value. A record of a secret that quotes
    /// the secret is not a record, it is a second copy.
    pub class: String,
    pub count: u32,
}

/// Where a model runs. Behaviour 2: every AI message carries this.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Locality {
    Local,
    Cloud,
}

impl Locality {
    pub fn as_str(self) -> &'static str {
        match self {
            Locality::Local => "LOCAL",
            Locality::Cloud => "CLOUD",
        }
    }
}

/// Behaviour 2's badge, built here rather than in the UI so a message cannot
/// be rendered without one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelBadge {
    pub model: String,
    pub locality: Locality,
}

#[derive(Debug, Clone, Default)]
pub struct GuardConfig {
    /// Behaviour 3: `ai.cloud_mask_hosts`, default OFF.
    pub cloud_mask_hosts: bool,
    /// Behaviour 4: `ai.audit_prompts`, default OFF.
    pub audit_prompts: bool,
    /// The operator's own patterns, as plain substrings.
    pub user_patterns: Vec<String>,
    /// This machine's hostname and username, for behaviour 3.
    pub hostname: String,
    pub username: String,
}

/// What a guarded request carries into the activity record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guarded {
    pub text: String,
    /// Behaviour 1: counted per class.
    pub redactions: Vec<Redaction>,
    pub badge: ModelBadge,
    /// Behaviour 4: the full prompt only when audit_prompts is on.
    pub audited_prompt: Option<String>,
}

impl Guarded {
    pub fn redaction_total(&self) -> u32 {
        self.redactions.iter().map(|r| r.count).sum()
    }
}

fn bump(out: &mut Vec<Redaction>, class: &str) {
    if let Some(r) = out.iter_mut().find(|r| r.class == class) {
        r.count += 1;
    } else {
        out.push(Redaction { class: class.to_string(), count: 1 });
    }
}

fn is_token_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/' | b'+' | b'=' | b':')
}

/// Replace every token starting with a known prefix.
fn redact_prefixes(text: &str, out: &mut Vec<Redaction>) -> String {
    let bytes = text.as_bytes();
    let mut result = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        let rest = &text[i..];
        let hit = PREFIXES
            .iter()
            .find(|(p, _)| rest.len() >= p.len() && rest.as_bytes()[..p.len()].eq_ignore_ascii_case(p.as_bytes()));
        // A prefix only counts at a token boundary, so "notghp_x" is not a
        // GitHub token and a sentence mentioning one is not mangled.
        let at_boundary = i == 0 || !is_token_byte(bytes[i - 1]);
        match hit {
            Some((_, class)) if at_boundary => {
                let mut j = i;
                while j < bytes.len() && is_token_byte(bytes[j]) {
                    j += 1;
                }
                result.push_str(MASK);
                bump(out, class);
                i = j;
            }
            _ => {
                let ch = text[i..].chars().next().expect("in bounds");
                result.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    result
}

/// Replace the VALUE after any `NAME=` / `NAME: ` whose name looks secret.
fn redact_named(text: &str, out: &mut Vec<Redaction>) -> String {
    let mut result = String::with_capacity(text.len());
    for (n, line) in text.split('\n').enumerate() {
        if n > 0 {
            result.push('\n');
        }
        // Each assignment on the line, so one clean pair does not shield a
        // secret one later on the same line.
        let mut rest = line;
        loop {
            let Some(sep) = rest.find(['=', ':']) else {
                result.push_str(rest);
                break;
            };
            let name = rest[..sep].rsplit([' ', ',', ';', '(', '{', '"']).next().unwrap_or("");
            let upper = name.to_uppercase();
            let secret = SECRET_NAME_PARTS.iter().any(|p| upper.contains(p))
                || SECRET_HEADERS.iter().any(|h| h.eq_ignore_ascii_case(name.trim()));
            let value_start = sep + 1;
            let after = &rest[value_start..];
            let vlen = after
                .char_indices()
                .find(|(_, c)| matches!(c, ' ' | ',' | ';' | ')' | '}' | '"'))
                .map(|(k, _)| k)
                .unwrap_or(after.len());
            result.push_str(&rest[..value_start]);
            if secret && vlen > 0 {
                result.push_str(MASK);
                bump(out, if upper.contains("PASSW") { "password" } else { "secret_name" });
            } else {
                result.push_str(&after[..vlen]);
            }
            rest = &after[vlen..];
        }
    }
    result
}

/// Behaviour 3's private-IP shapes. Reuses the Agent's definition of private
/// by range rather than by regex, because 10.0.0.1 and 172.32.0.1 differ only
/// in the range they fall in.
fn is_private_ipv4(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    let mut o = [0u16; 4];
    for (i, p) in parts.iter().enumerate() {
        match p.parse::<u16>() {
            Ok(v) if v <= 255 && !p.is_empty() && p.len() <= 3 => o[i] = v,
            _ => return false,
        }
    }
    o[0] == 10
        || (o[0] == 192 && o[1] == 168)
        || (o[0] == 172 && (16..=31).contains(&o[1]))
        || o[0] == 127
        || (o[0] == 169 && o[1] == 254)
}

fn mask_identifiers(text: &str, cfg: &GuardConfig, out: &mut Vec<Redaction>) -> String {
    let mut s = text.to_string();
    if !cfg.hostname.is_empty() && s.contains(&cfg.hostname) {
        let n = s.matches(&cfg.hostname).count() as u32;
        s = s.replace(&cfg.hostname, HOST_MASK);
        for _ in 0..n {
            bump(out, "hostname");
        }
    }
    if !cfg.username.is_empty() && s.contains(&cfg.username) {
        let n = s.matches(&cfg.username).count() as u32;
        s = s.replace(&cfg.username, USER_MASK);
        for _ in 0..n {
            bump(out, "username");
        }
    }
    // Private IPs, token by token so a public address is left alone.
    let mut result = String::with_capacity(s.len());
    for (i, tok) in s.split(' ').enumerate() {
        if i > 0 {
            result.push(' ');
        }
        let trimmed = tok.trim_end_matches([',', ';', ')', '"', '.']);
        if !trimmed.is_empty() && is_private_ipv4(trimmed) {
            result.push_str(IP_MASK);
            result.push_str(&tok[trimmed.len()..]);
            bump(out, "private_ip");
        } else {
            result.push_str(tok);
        }
    }
    result
}

/// Behaviour 1: everything on the way to a model passes through here.
///
/// A LOCAL model gets the text unredacted — redacting it would damage the
/// answer for no gain, since nothing left the machine. That asymmetry is the
/// whole reason locality is a hard-typed field rather than a hint.
pub fn guard(text: &str, model: &str, locality: Locality, cfg: &GuardConfig) -> Guarded {
    let mut redactions = Vec::new();
    let out = match locality {
        Locality::Local => text.to_string(),
        Locality::Cloud => {
            let mut s = redact_prefixes(text, &mut redactions);
            s = redact_named(&s, &mut redactions);
            for pat in &cfg.user_patterns {
                if !pat.is_empty() && s.contains(pat.as_str()) {
                    let n = s.matches(pat.as_str()).count() as u32;
                    s = s.replace(pat.as_str(), MASK);
                    for _ in 0..n {
                        bump(&mut redactions, "user_pattern");
                    }
                }
            }
            // Behaviour 3, and only when asked: masking hostnames by default
            // would make answers about this machine useless.
            if cfg.cloud_mask_hosts {
                s = mask_identifiers(&s, cfg, &mut redactions);
            }
            s
        }
    };
    Guarded {
        text: out,
        redactions,
        badge: ModelBadge { model: model.to_string(), locality },
        // Behaviour 4: the prompt is kept only when audit_prompts is on, and
        // the AUDITED copy is the redacted one — storing the pre-redaction
        // text would put the secrets back on disk that P6 just removed.
        audited_prompt: None,
    }
}

/// Behaviour 4: attach the full prompt for local review. Separate from
/// `guard` so the default path cannot accidentally retain it.
pub fn with_audit(mut g: Guarded, cfg: &GuardConfig) -> Guarded {
    if cfg.audit_prompts {
        g.audited_prompt = Some(g.text.clone());
    }
    g
}

/// Behaviour 5: the status bar's LocalBadge turns amber while any cloud route
/// is enabled. "Any" is the point — one cloud role is enough.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LocalBadgeState {
    /// Everything local.
    Green,
    /// At least one role routes to a cloud model.
    Amber,
}

pub fn local_badge(role_localities: &[Locality]) -> LocalBadgeState {
    if role_localities.iter().any(|l| *l == Locality::Cloud) {
        LocalBadgeState::Amber
    } else {
        LocalBadgeState::Green
    }
}
