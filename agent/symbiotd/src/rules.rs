//! The rules engine — `03-agent/03-event-pipeline/rules-engine`.
//!
//! YAML in, alerts out. `rule-format.md` is the contract; conditions are a
//! small tree (`all`/`any`/`not`/leaf) and the leaf operators are fixed.
//!
//! ponytail: `serde_yaml` is deprecated upstream but still the shortest
//! correct path — it parses to `serde_json::Value` shape and its errors carry
//! `location()`, which is what behaviour 1's "listed with its error" needs. A
//! hand-written subset parser was the alternative and would be more code with
//! worse errors. Swap for `saphyr` if the crate ever breaks.

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Behaviour 5: correlation state is capped, LRU.
pub const MAX_CORRELATION_TUPLES: usize = 100_000;
/// Behaviour 4: evidence appended up to 100.
pub const MAX_EVIDENCE: usize = 100;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Rule {
    pub id: String,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub mode: Mode,
    /// Which `event.category` this rule can match. Behaviour 2 indexes on it,
    /// so a rule that names none is evaluated against everything — which is
    /// the slow path, not a free pass.
    #[serde(default)]
    pub category: Option<String>,
    #[serde(rename = "match")]
    pub match_: Condition,
    #[serde(default)]
    pub correlate: Option<Correlate>,
    pub output: Output,
    #[serde(default)]
    pub suppress: Vec<Condition>,
    #[serde(default)]
    pub created_by: Option<String>,
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Alert,
    /// Behaviour 6: stores a suggestion and NEVER writes a training label.
    LabelCandidate,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Condition {
    All { all: Vec<Condition> },
    Any { any: Vec<Condition> },
    Not { not: Box<Condition> },
    Leaf(Leaf),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Leaf {
    pub field: String,
    pub op: String,
    #[serde(default)]
    pub value: Option<Value>,
    #[serde(default)]
    pub case_insensitive: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Correlate {
    pub group_by: Vec<String>,
    pub window: String,
    #[serde(default)]
    pub count_gte: Option<u64>,
    #[serde(default)]
    pub distinct: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Output {
    pub severity: u8,
    pub category: String,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub summary: HashMap<String, String>,
    #[serde(default)]
    pub technical: Option<String>,
    #[serde(default)]
    pub group_key: Option<String>,
    #[serde(default)]
    pub suggested_actions: Vec<Value>,
}

/// A rule that did not load, kept so `rules.list` can show it (behaviour 1).
#[derive(Debug, Clone, PartialEq)]
pub struct DisabledRule {
    pub id: String,
    pub error: String,
}

/// Parse one YAML document holding a list of rules.
///
/// Returns the rules that validated and, separately, the ones that did not
/// with their error. A whole file is NOT rejected for one bad rule: an
/// operator's other rules are the ones protecting the machine right now.
pub fn parse_rules(yaml: &str, file: &str) -> (Vec<Rule>, Vec<DisabledRule>) {
    let docs: Vec<Value> = match serde_yaml::from_str::<Value>(yaml) {
        Ok(Value::Array(a)) => a,
        Ok(Value::Object(o)) => vec![Value::Object(o)],
        Ok(_) => {
            return (
                Vec::new(),
                vec![DisabledRule {
                    id: file.to_string(),
                    error: "a rules file must be a list of rules".into(),
                }],
            )
        }
        Err(e) => {
            // The location is why serde_yaml is worth keeping: "line 14" is
            // actionable where "invalid type" alone is not.
            let where_ = e
                .location()
                .map(|l| format!(" at line {}, column {}", l.line(), l.column()))
                .unwrap_or_default();
            return (
                Vec::new(),
                vec![DisabledRule {
                    id: file.to_string(),
                    error: format!("{file} is not valid YAML{where_}: {e}"),
                }],
            );
        }
    };

    let (mut ok, mut bad) = (Vec::new(), Vec::new());
    for d in docs {
        let id = d
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("<no id>")
            .to_string();
        match serde_json::from_value::<Rule>(d) {
            Ok(r) => match validate(&r) {
                Ok(()) => ok.push(r),
                Err(e) => bad.push(DisabledRule { id, error: e }),
            },
            Err(e) => bad.push(DisabledRule { id, error: e.to_string() }),
        }
    }
    (ok, bad)
}

/// Checks the parts serde cannot: operator names, regex syntax, severity range
/// and the correlation window.
///
/// An unknown operator is REFUSED rather than treated as never-matching. A
/// condition that silently matches nothing is a rule the operator believes is
/// protecting them.
pub fn validate(r: &Rule) -> Result<(), String> {
    if r.id.trim().is_empty() {
        return Err("a rule needs an id".into());
    }
    if !(1..=5).contains(&r.output.severity) {
        return Err(format!("severity {} is outside 1-5", r.output.severity));
    }
    check_condition(&r.match_)?;
    for s in &r.suppress {
        check_condition(s)?;
    }
    if let Some(c) = &r.correlate {
        parse_window(&c.window)
            .ok_or_else(|| format!("window {:?} is not a duration like 30s, 5m or 2h", c.window))?;
        if c.count_gte.is_none() && c.distinct.is_none() {
            return Err("correlate needs count_gte or distinct".into());
        }
        if c.group_by.is_empty() {
            return Err("correlate needs at least one group_by field".into());
        }
    }
    Ok(())
}

const OPS: [&str; 15] = [
    "eq", "ne", "in", "not_in", "contains", "starts_with", "ends_with", "regex", "gt", "gte",
    "lt", "lte", "cidr", "exists", "missing",
];

fn check_condition(c: &Condition) -> Result<(), String> {
    match c {
        Condition::All { all } => all.iter().try_for_each(check_condition),
        Condition::Any { any } => any.iter().try_for_each(check_condition),
        Condition::Not { not } => check_condition(not),
        Condition::Leaf(l) => {
            if l.op == "in_list" {
                // The source must be named explicitly. Availability is checked
                // for the whole rule before live or replay evaluation.
                let name = l.value.as_ref().and_then(Value::as_str).unwrap_or("");
                if name.is_empty() || name.len() > 80 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) {
                    return Err("in_list needs a valid named lookup list".into());
                }
                return Ok(());
            }
            if !OPS.contains(&l.op.as_str()) {
                return Err(format!("unknown operator {:?} on field {:?}", l.op, l.field));
            }
            if l.op == "regex" {
                let pat = l.value.as_ref().and_then(|v| v.as_str()).unwrap_or("");
                // RE2 semantics: the `regex` crate is linear-time and has no
                // backtracking, so a rule cannot be written that hangs the
                // pipeline. Compiled here so a bad pattern disables its own
                // rule at load rather than failing per event.
                Regex::new(pat).map_err(|e| format!("bad regex on {:?}: {e}", l.field))?;
            }
            if matches!(l.op.as_str(), "exists" | "missing") {
                return Ok(());
            }
            if l.value.is_none() {
                return Err(format!("op {:?} on {:?} needs a value", l.op, l.field));
            }
            Ok(())
        }
    }
}

/// `30s`, `5m`, `2h`. Returns None for anything else, which the caller turns
/// into a disabled rule rather than a default window.
pub fn parse_window(s: &str) -> Option<Duration> {
    let s = s.trim();
    let (num, unit) = s.split_at(s.len().checked_sub(1)?);
    let n: u64 = num.parse().ok()?;
    if n == 0 {
        return None;
    }
    match unit {
        "s" => Some(Duration::from_secs(n)),
        "m" => Some(Duration::from_secs(n * 60)),
        "h" => Some(Duration::from_secs(n * 3600)),
        _ => None,
    }
}

/// Dotted-path lookup, the same shape `normalize` uses.
pub fn get_path<'a>(v: &'a Value, path: &str) -> Option<&'a Value> {
    let mut cur = v;
    for seg in path.split('.') {
        cur = cur.get(seg)?;
    }
    Some(cur)
}

/// Behaviour 2's index: category -> rules, plus the rules that match any.
#[derive(Default)]
pub struct RuleSet {
    by_category: HashMap<String, Vec<usize>>,
    any_category: Vec<usize>,
    pub rules: Vec<Rule>,
    pub disabled: Vec<DisabledRule>,
    /// Behaviour 7: per rule id.
    pub suppressed: HashMap<String, u64>,
}

impl RuleSet {
    pub fn new(rules: Vec<Rule>, disabled: Vec<DisabledRule>) -> Self {
        let mut by_category: HashMap<String, Vec<usize>> = HashMap::new();
        let mut any_category = Vec::new();
        for (i, r) in rules.iter().enumerate() {
            if !r.enabled {
                continue;
            }
            match &r.category {
                Some(c) => by_category.entry(c.clone()).or_default().push(i),
                None => any_category.push(i),
            }
        }
        Self { by_category, any_category, rules, disabled, suppressed: HashMap::new() }
    }

    /// The rules that could match this event. Behaviour 2: a non-matching
    /// category is not evaluated at all, which is where the throughput budget
    /// is won — 500 rules is only expensive if every one is tried.
    pub fn candidates(&self, category: &str) -> Vec<&Rule> {
        self.by_category
            .get(category)
            .into_iter()
            .flatten()
            .chain(self.any_category.iter())
            .map(|&i| &self.rules[i])
            .collect()
    }

    pub fn enabled_count(&self) -> usize {
        self.rules.iter().filter(|r| r.enabled).count()
    }

    /// What `rules.list` answers — behaviour 1's "show the ones that did not
    /// load, with their error".
    ///
    /// A rule that failed to parse is listed BESIDE the ones that work, not
    /// omitted: a file that half-loads is the worst outcome, because the
    /// Agent starts, the list looks normal, and the rule the user was relying
    /// on is simply not there. Here it is visible, with the reason.
    ///
    /// The `match` condition is deliberately NOT serialised. It is the one
    /// field that cannot be rendered as a sentence, and a screen showing a
    /// nested boolean tree teaches nobody anything — the plain summary the
    /// rule writes is what a reader needs, and `mode` plus `category` say
    /// what it does.
    pub fn to_json(&self) -> Value {
        let mut items: Vec<Value> = self
            .rules
            .iter()
            .map(|r| {
                serde_json::json!({
                    "id": r.id,
                    "enabled": r.enabled,
                    "mode": match r.mode {
                        Mode::Alert => "alert",
                        Mode::LabelCandidate => "label_candidate",
                    },
                    "category": r.category,
                    "severity": r.output.severity,
                    "alert_category": r.output.category,
                    "confidence": r.output.confidence,
                    // The sentence a user would read if this rule fired. It is
                    // the template, unfilled — which is the honest thing to
                    // show for a rule that has not fired.
                    "what": r.output.summary.get("what"),
                    "suppressed": self.suppressed.get(&r.id).copied().unwrap_or(0),
                    "created_by": r.created_by,
                    "error": Value::Null,
                })
            })
            .collect();
        items.extend(self.disabled.iter().map(|d| {
            serde_json::json!({
                "id": d.id,
                "enabled": false,
                "mode": Value::Null,
                "error": d.error,
            })
        }));
        serde_json::json!({
            "items": items,
            "enabled": self.enabled_count(),
            "disabled": self.disabled.len(),
        })
    }
}

/// A lookup generation used by both live detection and replay. A missing
/// list is distinct from a present empty list.
pub trait ListLookup {
    fn has(&self, name: &str) -> bool;
    fn contains(&self, name: &str, value: &str) -> bool;
}

impl ListLookup for HashMap<String, Vec<String>> {
    fn has(&self, name: &str) -> bool { self.contains_key(name) }
    fn contains(&self, name: &str, value: &str) -> bool {
        self.get(name).is_some_and(|values| values.iter().any(|item| item == value))
    }
}

/// A missing named list makes the result of the whole rule unknown, including
/// lists inside negations and suppressions. Treating the leaf as false would
/// let those rules raise alerts that a complete list might have suppressed.
pub fn lookup_lists_available(rule: &Rule, lists: &dyn ListLookup) -> bool {
    fn available(condition: &Condition, lists: &dyn ListLookup) -> bool {
        match condition {
            Condition::All { all } => all.iter().all(|item| available(item, lists)),
            Condition::Any { any } => any.iter().all(|item| available(item, lists)),
            Condition::Not { not } => available(not, lists),
            Condition::Leaf(leaf) if leaf.op == "in_list" => leaf
                .value
                .as_ref()
                .and_then(Value::as_str)
                .is_some_and(|name| lists.has(name)),
            Condition::Leaf(_) => true,
        }
    }
    available(&rule.match_, lists)
        && rule
            .suppress
            .iter()
            .all(|condition| available(condition, lists))
}

/// Does this condition match the event?
pub fn matches(c: &Condition, event: &Value, lists: &dyn ListLookup) -> bool {
    match c {
        Condition::All { all } => all.iter().all(|x| matches(x, event, lists)),
        Condition::Any { any } => any.iter().any(|x| matches(x, event, lists)),
        Condition::Not { not } => !matches(not, event, lists),
        Condition::Leaf(l) => leaf_matches(l, event, lists),
    }
}

fn leaf_matches(l: &Leaf, event: &Value, lists: &dyn ListLookup) -> bool {
    let got = get_path(event, &l.field);
    match l.op.as_str() {
        "exists" => return got.is_some_and(|v| !v.is_null()),
        "missing" => return got.map_or(true, |v| v.is_null()),
        _ => {}
    }
    let Some(got) = got else { return false };
    let want = l.value.as_ref();

    let as_s = |v: &Value| match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    };
    let fold = |s: String| if l.case_insensitive { s.to_lowercase() } else { s };

    match l.op.as_str() {
        "eq" => want.is_some_and(|w| cmp_eq(got, w, l.case_insensitive)),
        "ne" => want.is_some_and(|w| !cmp_eq(got, w, l.case_insensitive)),
        "in" => want
            .and_then(|w| w.as_array())
            .is_some_and(|a| a.iter().any(|w| cmp_eq(got, w, l.case_insensitive))),
        "not_in" => want
            .and_then(|w| w.as_array())
            .is_some_and(|a| !a.iter().any(|w| cmp_eq(got, w, l.case_insensitive))),
        "contains" => match (as_s(got), want.and_then(as_s)) {
            (Some(h), Some(n)) => fold(h).contains(&fold(n)),
            _ => false,
        },
        "starts_with" => match (as_s(got), want.and_then(as_s)) {
            (Some(h), Some(n)) => fold(h).starts_with(&fold(n)),
            _ => false,
        },
        "ends_with" => match (as_s(got), want.and_then(as_s)) {
            (Some(h), Some(n)) => fold(h).ends_with(&fold(n)),
            _ => false,
        },
        "regex" => match (as_s(got), want.and_then(|v| v.as_str())) {
            // Compiled per call. ponytail: fine at 5k events/s against an
            // indexed candidate set; cache per rule if a profile says the
            // compile dominates.
            (Some(h), Some(p)) => Regex::new(p).map(|re| re.is_match(&h)).unwrap_or(false),
            _ => false,
        },
        "gt" | "gte" | "lt" | "lte" => match (got.as_f64(), want.and_then(|v| v.as_f64())) {
            (Some(a), Some(b)) => match l.op.as_str() {
                "gt" => a > b,
                "gte" => a >= b,
                "lt" => a < b,
                _ => a <= b,
            },
            _ => false,
        },
        "cidr" => match (as_s(got), want) {
            (Some(ip), Some(w)) => {
                let nets: Vec<String> = match w {
                    Value::String(s) => vec![s.clone()],
                    Value::Array(a) => a.iter().filter_map(as_s).collect(),
                    _ => vec![],
                };
                nets.iter().any(|n| cidr_match(&ip, n))
            }
            _ => false,
        },
        // An unknown list is NOT a match. A rule referring to a list nobody
        // defined must not quietly match everything.
        "in_list" => match (as_s(got), want.and_then(|v| v.as_str())) {
            (Some(v), Some(name)) => lists.contains(name, &v),
            _ => false,
        },
        _ => false,
    }
}

fn cmp_eq(got: &Value, want: &Value, ci: bool) -> bool {
    if !ci {
        return got == want;
    }
    match (got.as_str(), want.as_str()) {
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => got == want,
    }
}

/// IPv4/IPv6 prefix match, using the stdlib's parser.
///
/// ponytail: no `ipnet` dependency — a prefix compare is a shift on the
/// address bytes, and the stdlib already parses both families correctly,
/// which is the part that is easy to get wrong.
pub fn cidr_match(ip: &str, cidr: &str) -> bool {
    use std::net::IpAddr;
    let Ok(addr) = ip.parse::<IpAddr>() else { return false };
    let (net, bits) = match cidr.split_once('/') {
        Some((n, b)) => (n, b.parse::<u32>().unwrap_or(u32::MAX)),
        None => (cidr, u32::MAX),
    };
    let Ok(net) = net.parse::<IpAddr>() else { return false };
    let (a, n) = match (addr, net) {
        (IpAddr::V4(a), IpAddr::V4(n)) => (a.octets().to_vec(), n.octets().to_vec()),
        (IpAddr::V6(a), IpAddr::V6(n)) => (a.octets().to_vec(), n.octets().to_vec()),
        // A v4 address never matches a v6 prefix. Comparing across families
        // is how an allowlist silently stops covering half the traffic.
        _ => return false,
    };
    let max = (a.len() * 8) as u32;
    let bits = if bits == u32::MAX { max } else { bits };
    if bits > max {
        return false;
    }
    let full = (bits / 8) as usize;
    if a[..full] != n[..full] {
        return false;
    }
    let rem = bits % 8;
    rem == 0 || {
        let mask = 0xFFu8 << (8 - rem);
        (a[full] & mask) == (n[full] & mask)
    }
}

/// `{{dotted.path}}` substitution. Behaviour 3: a missing field renders as
/// `unknown` rather than leaving the braces on screen, which is what a user
/// would otherwise read as a broken alert.
pub fn render(template: &str, event: &Value, rule_id: &str) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            return out;
        };
        let path = after[..end].trim();
        let v = if path == "rule.id" {
            Some(Value::String(rule_id.to_string()))
        } else {
            get_path(event, path).cloned()
        };
        out.push_str(&match v {
            Some(Value::String(s)) => s,
            Some(Value::Null) | None => "unknown".to_string(),
            Some(other) => other.to_string(),
        });
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

/// Behaviour 5's correlation window, per `group_by` tuple.
pub struct Correlator {
    /// tuple -> (hits or distinct values, window start). Insertion-ordered so
    /// the oldest is evicted first — an LRU without a dependency.
    state: Vec<(String, Window)>,
    cap: usize,
}

struct Window {
    started: Instant,
    hits: u64,
    distinct: Vec<String>,
}

impl Default for Correlator {
    fn default() -> Self {
        Self::new(MAX_CORRELATION_TUPLES)
    }
}

impl Correlator {
    pub fn new(cap: usize) -> Self {
        Self { state: Vec::new(), cap }
    }

    pub fn len(&self) -> usize {
        self.state.len()
    }

    pub fn is_empty(&self) -> bool {
        self.state.is_empty()
    }

    /// Returns true when the rule should fire now.
    ///
    /// `now` is passed in so a test can drive the window without sleeping —
    /// a correlation test that waits five real minutes does not get run.
    pub fn observe(
        &mut self,
        tuple: String,
        c: &Correlate,
        distinct_value: Option<String>,
        now: Instant,
    ) -> bool {
        let window = parse_window(&c.window).unwrap_or(Duration::from_secs(300));
        let pos = self.state.iter().position(|(k, _)| *k == tuple);
        let idx = match pos {
            Some(i) => {
                // Re-arm: an expired window starts again rather than carrying
                // its old count, or a rule that fired once would fire forever.
                if now.duration_since(self.state[i].1.started) > window {
                    self.state[i].1 = Window { started: now, hits: 0, distinct: Vec::new() };
                }
                i
            }
            None => {
                if self.state.len() >= self.cap {
                    self.state.remove(0);
                }
                self.state
                    .push((tuple, Window { started: now, hits: 0, distinct: Vec::new() }));
                self.state.len() - 1
            }
        };

        let w = &mut self.state[idx].1;
        w.hits += 1;
        if let Some(v) = distinct_value {
            if !w.distinct.contains(&v) {
                w.distinct.push(v);
            }
        }
        let reached = match (c.count_gte, &c.distinct) {
            (_, Some(_)) => c.count_gte.unwrap_or(1) <= w.distinct.len() as u64,
            (Some(n), None) => w.hits >= n,
            (None, None) => false,
        };
        if reached {
            // Fire ONCE per window: the window is reset so the next hit starts
            // a fresh count, which is what "then re-arme after the window
            // passes" means in practice.
            *w = Window { started: now, hits: 0, distinct: Vec::new() };
        }
        reached
    }
}

/// Behaviour 4's group key, used to update an open alert instead of making
/// another one.
pub fn group_key(r: &Rule, event: &Value) -> String {
    match &r.output.group_key {
        Some(t) => render(t, event, &r.id),
        // Without a template, one alert per rule per event is the honest
        // default — grouping everything from a rule together would merge
        // unrelated findings.
        None => format!("{}:{}", r.id, render("{{event.id}}", event, &r.id)),
    }
}
