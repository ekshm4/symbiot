//! Redaction — `03-agent/02-capture-core/redaction`, behaviours 2, 3, 4, 6, 7.
//!
//! P6 is a hard line, which is why this exists in increment 0 rather than
//! later: nothing can be stored before there is something to redact it.
//!
//! Behaviour 1 (HTTP headers) and 5 (user regex) are not pulled into increment
//! 0 — there is no HTTP capture yet, and custom rules need the config
//! validation path. No regex engine is used, so built-in patterns are
//! hand-scanned; that keeps the hot path allocation-light for behaviour 7.

/// The replacement the prototype uses, kept verbatim.
pub const MASK: &str = "••• redacted •••";

/// One recorded redaction, appended to `symbiot.redactions` (behaviour 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
    pub field: String,
    pub reason: String,
}

/// Names whose assigned value is secret regardless of its shape (behaviour 3).
const SECRET_NAME_PARTS: [&str; 7] = [
    "SECRET", "TOKEN", "PASSWORD", "PASSWD", "API_KEY", "PRIVATE", "CREDENTIAL",
];

/// The prefix shapes behaviour 2 names. The matcher in `match_prefix_at` holds
/// these inline for speed; this table is the readable list, and a test asserts
/// the two agree so they cannot drift apart.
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

/// A 256-entry table, because this is tested once per input byte and six
/// comparisons per byte is what actually blew behaviour 7's budget — a 4 KB
/// line of nothing but spaces measured 23.6 us with no secret matching
/// involved at all. One load replaces the comparisons.
const TOKEN: [bool; 256] = {
    let mut t = [false; 256];
    let mut i = 0usize;
    while i < 256 {
        let c = i as u8;
        t[i] = c.is_ascii_alphanumeric()
            || c == b'_' || c == b'-' || c == b'/' || c == b'+' || c == b'.';
        i += 1;
    }
    t
};

/// The only bytes that can begin a known secret prefix.
const TRIGGER: [bool; 256] = {
    let mut t = [false; 256];
    t[b'A' as usize] = true;
    t[b'g' as usize] = true;
    t[b's' as usize] = true;
    t[b'x' as usize] = true;
    t
};

#[inline(always)]
fn is_token_byte(c: u8) -> bool {
    TOKEN[c as usize]
}

fn is_token_char(c: char) -> bool {
    (c as u32) < 256 && TOKEN[c as usize]
}

/// A JWT is three base64url segments separated by dots, header first.
///
/// Written without `split().collect()` because this is called for every token
/// run on the hot path and one Vec allocation per run put behaviour 7's p99 an
/// order of magnitude over budget.
fn looks_like_jwt(s: &str) -> bool {
    if !s.starts_with("eyJ") {
        return false;
    }
    let b = s.as_bytes();
    let mut seg_len = 0usize;
    let mut segs = 0usize;
    for &c in b {
        if c == b'.' {
            if seg_len < 4 {
                return false;
            }
            segs += 1;
            seg_len = 0;
            if segs > 2 {
                return false;
            }
        } else if c.is_ascii_alphanumeric() || c == b'-' || c == b'_' {
            seg_len += 1;
        } else {
            return false;
        }
    }
    segs == 2 && seg_len >= 4
}

/// Google API keys: `AIza` then 35 more key characters.
fn looks_like_google_key(s: &str) -> bool {
    s.len() == 39 && s.starts_with("AIza") && s[4..].chars().all(is_token_char)
}

/// Case-insensitive "does this name contain any secret word", without
/// allocating an uppercased copy per word — behaviour 7's budget is tight
/// enough that a 4 KB line's worth of allocations shows up.
fn name_is_secret(name: &str) -> bool {
    let n = name.as_bytes();
    SECRET_NAME_PARTS.iter().any(|pat| {
        let p = pat.as_bytes();
        if p.len() > n.len() {
            return false;
        }
        (0..=n.len() - p.len()).any(|i| {
            (0..p.len()).all(|j| n[i + j].eq_ignore_ascii_case(&p[j]))
        })
    })
}

/// Does a known prefix start at absolute index `i` of `b`, and is there enough
/// tail after it to be a real token? Returns the ABSOLUTE index.
#[inline]
fn match_prefix_at(b: &[u8], i: usize) -> Option<(usize, &'static str)> {
    let at = |p: &str| -> bool {
        let pb = p.as_bytes();
        let tail = i + pb.len();
        // A BOUNDED tail check: eight token bytes must follow. Counting the
        // whole remaining run instead made this O(run) per candidate byte and
        // doubled the p99 — the previous attempt at making this faster.
        tail + 8 <= b.len()
            && &b[i..tail] == pb
            && b[tail..tail + 8].iter().all(|c| is_token_byte(*c))
    };
    match (b[i], b[i + 1]) {
        (b'A', b'K') if at("AKIA") => Some((i, "aws_access_key_id")),
        (b'A', b'S') if at("ASIA") => Some((i, "aws_access_key_id")),
        (b'A', b'I') => {
            // A Google key is exactly 39 characters, so the span is known
            // without walking the run.
            if i + 39 <= b.len() && b[i..].starts_with(b"AIza") {
                let s = std::str::from_utf8(&b[i..i + 39]).ok()?;
                if looks_like_google_key(s) { return Some((i, "google_api_key")); }
            }
            None
        }
        (b'g', b'h') if at("ghp_") || at("gho_") || at("ghs_") => Some((i, "github_token")),
        (b'g', b'l') if at("glpat-") => Some((i, "gitlab_token")),
        (b's', b'k') if at("sk_live_") => Some((i, "stripe_live_key")),
        (b'x', b'o') if at("xoxb-") || at("xoxp-") => Some((i, "slack_token")),
        _ => None,
    }
}

/// Redact one string, returning the cleaned value and what was found.
///
/// `field` is the path recorded in `symbiot.redactions`. The original value is
/// never logged or retained (behaviour 4) — it is dropped with the input.
pub fn redact_str(field: &str, input: &str) -> (String, Vec<Redaction>) {
    let mut found: Vec<Redaction> = Vec::new();

    // PEM private key blocks are multi-line and swallow everything between
    // their markers, so they are handled before any token scanning.
    if let Some(start) = input.find("-----BEGIN") {
        if let Some(kw) = input[start..].find("PRIVATE KEY-----") {
            let after = start + kw + "PRIVATE KEY-----".len();
            let end = match input[after..].find("-----END") {
                Some(e) => match input[after + e..].find("-----") {
                    Some(t) => {
                        let close = after + e + t + "-----".len();
                        // Swallow a trailing newline so the block leaves nothing.
                        if input[close..].starts_with('\n') { close + 1 } else { close }
                    }
                    None => input.len(),
                },
                None => input.len(),
            };
            let mut out = String::with_capacity(input.len());
            out.push_str(&input[..start]);
            out.push_str(MASK);
            out.push_str(&input[end.min(input.len())..]);
            found.push(Redaction {
                field: field.to_string(),
                reason: "pem_private_key".to_string(),
            });
            return (out, found);
        }
    }

    let b = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0usize;

    // ONE pass. The secret position is found while the run is being walked,
    // rather than by re-scanning the run afterwards: two passes over a 4 KB
    // line put behaviour 7's p99 at 17-24 us across identical runs, straddling
    // the budget, and a budget only sometimes met is not met.
    while i < b.len() {
        if !is_token_byte(b[i]) {
            let gap = i;
            while i < b.len() && !is_token_byte(b[i]) {
                i += 1;
            }
            out.push_str(&input[gap..i]);
            continue;
        }
        let start = i;
        let mut hit: Option<(usize, &'static str)> = None;
        while i < b.len() && is_token_byte(b[i]) {
            if hit.is_none() && TRIGGER[b[i] as usize] && i + 1 < b.len() {
                hit = match_prefix_at(b, i);
            }
            i += 1;
        }
        let run = &input[start..i];

        // Is this run the value of a `NAME=` assignment whose name says secret?
        let named_secret = if start > 0 && b[start - 1] == b'=' {
            let mut ns = start - 1;
            while ns > 0 && is_token_byte(b[ns - 1]) {
                ns -= 1;
            }
            let name = &input[ns..start - 1];
            if name_is_secret(name) { Some(name) } else { None }
        } else {
            None
        };

        if let Some(name) = named_secret {
            out.push_str(MASK);
            found.push(Redaction {
                field: format!("{field}[{name}]"),
                reason: "secret_name".to_string(),
            });
            continue;
        }

        // A JWT is only a JWT at the start of a run, so it is checked once here
        // rather than at every byte.
        if hit.is_none() && run.len() >= 16 && run.starts_with("eyJ") && looks_like_jwt(run) {
            hit = Some((0, "jwt"));
        }

        match hit {
            Some((at, reason)) if at >= start => {
                let rel = at - start;
                out.push_str(&run[..rel]);
                out.push_str(MASK);
                found.push(Redaction {
                    field: field.to_string(),
                    reason: reason.to_string(),
                });
            }
            Some((at, reason)) => {
                out.push_str(&run[..at]);
                out.push_str(MASK);
                found.push(Redaction {
                    field: field.to_string(),
                    reason: reason.to_string(),
                });
            }
            None => out.push_str(run),
        }
    }

    (out, found)
}

/// Redact a command line given as argv (behaviour 3's usual shape).
pub fn redact_args(field: &str, args: &[String]) -> (Vec<String>, Vec<Redaction>) {
    let mut out = Vec::with_capacity(args.len());
    let mut all = Vec::new();
    for (i, a) in args.iter().enumerate() {
        let (clean, mut f) = redact_str(&format!("{field}[{i}]"), a);
        out.push(clean);
        all.append(&mut f);
    }
    (out, all)
}

// ---------------------------------------------------------------------------
// Behaviour 1: HTTP header names whose value is a credential.
// ---------------------------------------------------------------------------

/// Header names whose value is redacted whatever it looks like.
///
/// Name-based, not shape-based, and that is the whole point: a `Cookie` value
/// is arbitrary opaque text with no pattern to match, and an `Authorization:
/// Basic ...` value is ordinary base64 that the built-in patterns deliberately
/// do NOT match — the clean corpus in `redaction_corpus.rs` is full of base64
/// that is not a secret, and matching it would blow behaviour 6's false
/// positive bar. So the only thing that makes these values secret is the name
/// they arrived under, and a shape-matching redactor misses every one of them.
///
/// Compared ASCII-case-insensitively, because HTTP header names are
/// case-insensitive on the wire: a capture that only masked the exact casing
/// written here would leak on the first client that sent `authorization:`.
pub const SECRET_HEADERS: [&str; 6] = [
    "Authorization",
    "Proxy-Authorization",
    "Cookie",
    "Set-Cookie",
    "X-Api-Key",
    "X-Auth-Token",
];

/// Is this header name one whose value must never be stored?
pub fn header_is_secret(name: &str) -> bool {
    let n = name.trim();
    SECRET_HEADERS.iter().any(|h| h.eq_ignore_ascii_case(n))
}

/// Behaviour 1: redact one header's value, by name.
///
/// The caller gets `MASK` rather than an empty string, because a missing
/// header and a withheld one mean different things to anyone reading the event
/// — "this request carried no Authorization" is a security finding and
/// "Symbiot removed it" is not.
///
/// `field` is the path the record names and the header's own name is appended
/// to it: behaviour 4's record has to say WHICH header was redacted, or a
/// request with six headers produces six indistinguishable entries.
///
/// A header that is NOT on the list still has its value scanned by the
/// ordinary matcher — a `Location:` can carry a signed URL — so nothing passes
/// through untouched merely for having an innocent name.
pub fn redact_header(field: &str, name: &str, value: &str) -> (String, Vec<Redaction>) {
    if header_is_secret(name) {
        return (
            MASK.to_string(),
            vec![Redaction {
                field: format!("{field}[{}]", name.trim()),
                reason: "secret_header".to_string(),
            }],
        );
    }
    redact_str(&format!("{field}[{}]", name.trim()), value)
}

/// Behaviour 1 over a whole header set, preserving order.
///
/// Order is preserved because `Set-Cookie` legitimately repeats and a consumer
/// that re-pairs names with values positionally would otherwise mis-attribute
/// them.
pub fn redact_headers(
    field: &str,
    headers: &[(String, String)],
) -> (Vec<(String, String)>, Vec<Redaction>) {
    let mut out = Vec::with_capacity(headers.len());
    let mut found = Vec::new();
    for (n, v) in headers {
        let (clean, mut r) = redact_header(field, n, v);
        found.append(&mut r);
        out.push((n.clone(), clean));
    }
    (out, found)
}

// ---------------------------------------------------------------------------
// Behaviour 5: user-supplied patterns.
// ---------------------------------------------------------------------------

/// One rule from `capture.redaction.custom_patterns`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomRule {
    pub name: String,
    pub regex: String,
    pub reason: String,
}

/// Behaviour 5's config limit: "max 100".
pub const CUSTOM_RULES_MAX: usize = 100;

/// Why a rule set was refused. A value rather than a formatted string, so the
/// config layer can name the offending rule in its own warning format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleError {
    /// Behaviour 5: "invalid regex is rejected at config validation".
    BadRegex { name: String, message: String },
    /// A rule with no name cannot be reported in `symbiot.redactions`, so it
    /// is refused rather than recorded as an anonymous match — a user who
    /// cannot tell which rule fired cannot tune it.
    MissingName { index: usize },
    TooMany { count: usize },
}

impl std::fmt::Display for RuleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleError::BadRegex { name, message } => write!(
                f,
                "capture.redaction.custom_patterns: rule \"{name}\" is not a valid \
                 regular expression: {message}"
            ),
            RuleError::MissingName { index } => write!(
                f,
                "capture.redaction.custom_patterns[{index}]: every rule needs a name, \
                 because the name is what `symbiot.redactions` reports"
            ),
            RuleError::TooMany { count } => write!(
                f,
                "capture.redaction.custom_patterns: {count} rules, over the limit of \
                 {CUSTOM_RULES_MAX}"
            ),
        }
    }
}

/// The built-in patterns plus the user's, compiled once.
///
/// Compiled at config load and never per event: compiling a pattern costs
/// orders of magnitude more than running one, and behaviour 7's whole budget
/// for a 4 KB line is 20 us.
#[derive(Debug)]
pub struct Rules {
    /// A single `RegexSet` is the prefilter: one pass says WHICH rules can
    /// match at all, so a config with 100 rules does not cost 100 passes over
    /// every command line. Without it behaviour 5 would quietly spend
    /// behaviour 7's entire budget, and the budget is already only just met.
    set: regex::RegexSet,
    compiled: Vec<(regex::Regex, String, String)>,
}

impl Rules {
    /// Behaviour 5's validation. Rejects the whole set rather than skipping a
    /// bad rule: a user who mistyped a pattern must be told, not silently run
    /// with one fewer protection than they configured.
    pub fn compile(rules: &[CustomRule]) -> Result<Rules, RuleError> {
        if rules.len() > CUSTOM_RULES_MAX {
            return Err(RuleError::TooMany { count: rules.len() });
        }
        let mut compiled = Vec::with_capacity(rules.len());
        let mut sources = Vec::with_capacity(rules.len());
        for (i, r) in rules.iter().enumerate() {
            if r.name.trim().is_empty() {
                return Err(RuleError::MissingName { index: i });
            }
            let re = regex::Regex::new(&r.regex).map_err(|e| RuleError::BadRegex {
                name: r.name.clone(),
                // Collapsed to one line: a regex syntax error is several lines
                // with an ASCII caret diagram, and the config warning it ends
                // up in is read as a single line in a terminal.
                message: e
                    .to_string()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
            })?;
            sources.push(r.regex.clone());
            // An unnamed reason would make `symbiot.redactions` say nothing
            // useful, so the rule's own name becomes the reason.
            let reason = if r.reason.trim().is_empty() {
                format!("custom:{}", r.name)
            } else {
                r.reason.clone()
            };
            compiled.push((re, r.name.clone(), reason));
        }
        // Every source compiled individually above, so this cannot fail for a
        // syntax reason; it can still fail on the combined program-size limit,
        // which is a real refusal and is reported as one rather than silently
        // dropping the prefilter and running all 100 patterns per event.
        let set = regex::RegexSet::new(&sources).map_err(|e| RuleError::BadRegex {
            name: "<combined set>".to_string(),
            message: e.to_string().split_whitespace().collect::<Vec<_>>().join(" "),
        })?;
        Ok(Rules { set, compiled })
    }

    pub fn is_empty(&self) -> bool {
        self.compiled.is_empty()
    }

    pub fn len(&self) -> usize {
        self.compiled.len()
    }

    /// The names of the rules, in config order — for a status or health view
    /// that has to show what is actually loaded.
    pub fn names(&self) -> Vec<&str> {
        self.compiled.iter().map(|(_, n, _)| n.as_str()).collect()
    }

    /// Redact with the built-in patterns AND the user's.
    ///
    /// Built-ins run FIRST, and the custom rules then run over the already
    /// masked text. The order is deliberate: running a custom rule first could
    /// rewrite a span in a way that leaves a built-in secret unrecognisable to
    /// the built-in matcher but still readable to a human. Built-ins first
    /// means every byte is either masked by the first thing that recognises it
    /// or survives both passes.
    pub fn redact_str(&self, field: &str, input: &str) -> (String, Vec<Redaction>) {
        let (mut text, mut found) = redact_str(field, input);
        if self.compiled.is_empty() {
            return (text, found);
        }
        let hits = self.set.matches(&text);
        if !hits.matched_any() {
            return (text, found);
        }
        for idx in hits.iter() {
            let (re, _name, reason) = &self.compiled[idx];
            // `replace_all` borrows when nothing matched, so a rule the
            // prefilter flagged but that no longer matches — because an
            // earlier rule already masked its span — costs no allocation and,
            // more importantly, records no redaction it did not make.
            if let std::borrow::Cow::Owned(s) = re.replace_all(&text, MASK) {
                text = s;
                found.push(Redaction {
                    field: field.to_string(),
                    reason: reason.clone(),
                });
            }
        }
        (text, found)
    }

    /// argv form, matching `redact_args`.
    pub fn redact_args(&self, field: &str, args: &[String]) -> (Vec<String>, Vec<Redaction>) {
        let mut out = Vec::with_capacity(args.len());
        let mut all = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let (clean, mut f) = self.redact_str(&format!("{field}[{i}]"), a);
            out.push(clean);
            all.append(&mut f);
        }
        (out, all)
    }
}

impl Default for Rules {
    fn default() -> Self {
        Rules::compile(&[]).expect("an empty rule set always compiles")
    }
}

#[cfg(test)]
mod prefix_agreement {
    use super::{redact_str, PREFIXES};

    /// The readable PREFIXES list and the hand-inlined matcher must agree.
    /// Inlining the prefixes for speed created exactly the kind of duplicated
    /// fact that drifts, so this is the check that stops it.
    #[test]
    fn every_listed_prefix_is_actually_matched() {
        for (p, reason) in PREFIXES {
            let sample = format!("x {p}{} y", "0123456789abcdef");
            let (_out, found) = redact_str("f", &sample);
            assert!(
                found.iter().any(|r| r.reason == reason),
                "prefix {p} is listed as {reason} but the matcher did not find it: {found:?}"
            );
        }
    }
}
