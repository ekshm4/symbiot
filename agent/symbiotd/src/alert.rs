//! Alerts — `alert-schema.md`, produced from rule matches.
//!
//! The rule engine parsed, validated and matched; nothing turned a match into
//! an alert, and nothing ran the rules against live events. So the App's
//! ALERTS tab — a main screen, with the inbox, the risk summary and the plain
//! wording all built and tested — showed "This Agent does not report alerts
//! yet." on a machine that was being watched the whole time.
//!
//! Three rules from the spec that this file exists to keep:
//!
//!   * **D-022: the Agent never writes an alert's prose with an LLM.** The
//!     `summary.what/why/todo` lines come from templates in the rule, filled
//!     with values from the event. A model is allowed to EXPLAIN an alert in
//!     the App; it is not allowed to author the sentence a user triages by.
//!   * **D-017: `suggested_actions` never execute.** They are copied from the
//!     rule as proposals. The App turns one into a plan through
//!     `actions.plan`, which is where a human sees it and agrees.
//!   * **§2.3 dedupe:** a repeat match on an open `group.key` increments
//!     `group.count` and appends evidence rather than making a second alert.
//!     Without it, one noisy program produces a thousand alerts and the inbox
//!     becomes the thing a user closes without reading.
//!
//! P5 runs through all of it: every value substituted into a summary came
//! from captured data. Substitution is ONE pass and the result is never
//! re-scanned, so a program named `{process.name}` cannot make the template
//! expand something else. The App renders the result as text.

use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::time::Instant;

use crate::rules::{get_path, Rule};

/// §1: 1 → FYI, 2–3 → WATCH, 4–5 → ACT NOW.
pub fn risk_label(severity: u8) -> &'static str {
    match severity {
        0 | 1 => "FYI",
        2 | 3 => "WATCH",
        _ => "ACT NOW",
    }
}

/// How much evidence one alert keeps. §1 caps `evidence.event_ids` at 100.
const EVIDENCE_MAX: usize = 100;

/// How many alerts the Agent holds in memory.
///
/// The store is where history belongs; this is the working set the inbox
/// reads. 500 is well past what a person triages in a sitting, and the
/// oldest RESOLVED ones go first so a full buffer never drops something still
/// open.
const ALERTS_MAX: usize = 500;

/// Fill `{a.b}` placeholders from the event.
///
/// One pass, left to right, no recursion: the replacement text is never
/// re-scanned for placeholders. A process literally named `{user.id}` would
/// otherwise have its name expanded into something else — captured data
/// steering the template is exactly P5's failure.
///
/// A placeholder with no value becomes `(unknown)` rather than being left as
/// `{process.name}`, because the raw brace on screen reads as a bug and
/// teaches the reader to distrust the whole line.
pub fn fill(template: &str, event: &Value) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find('}') {
            Some(close) => {
                let path = &after[..close];
                let v = get_path(event, path);
                out.push_str(&match v {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Number(n)) => n.to_string(),
                    Some(Value::Bool(b)) => b.to_string(),
                    _ => "(unknown)".to_string(),
                });
                rest = &after[close + 1..];
            }
            // An unclosed brace is kept as written. Swallowing the rest of
            // the line would silently shorten a summary.
            None => {
                out.push('{');
                rest = after;
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

/// The entity quick-refs §1 lists, for the ones this event carries.
///
/// Only fields that are present: an entity map with `destination.ip: null` in
/// it would have the App render an empty row for an address that was never
/// involved.
fn entities(event: &Value) -> Value {
    // NESTED, not flat dotted keys.
    //
    // `alert-schema.md` §1 lists them as `process.pid`, `destination.ip` and
    // so on, which reads either way; the App's `Alert["entities"]` type takes
    // it as nested objects, and that is the normal reading of JSON. This
    // emitted `{"process.name": "x"}` until the App's own types rejected it,
    // at which point a typed client would have dropped every entity on the
    // floor — silently, because they are optional.
    let mut out = Map::new();
    for (group, field, path) in [
        ("process", "pid", "process.pid"),
        ("process", "name", "process.name"),
        ("process", "executable", "process.executable"),
        ("destination", "ip", "destination.ip"),
        ("destination", "port", "destination.port"),
        ("file", "path", "file.path"),
        ("user", "name", "user.name"),
        ("user", "id", "user.id"),
        ("device", "serial", "device.serial"),
    ] {
        let Some(v) = get_path(event, path) else { continue };
        if v.is_null() {
            continue;
        }
        // Only groups that have something: an `entities.destination` holding
        // nothing would have the App render an empty row for an address that
        // was never involved.
        out.entry(group.to_string())
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .expect("just inserted an object")
            .insert(field.to_string(), v.clone());
    }
    Value::Object(out)
}

/// Build the alert §1 describes from one rule match.
pub fn build(rule: &Rule, event: &Value, agent_id: &str, id: &str, now: &str) -> Value {
    let o = &rule.output;
    let sev = o.severity.clamp(1, 5);
    let summary = |k: &str| -> String {
        o.summary.get(k).map(|t| fill(t, event)).unwrap_or_default()
    };
    json!({
        "schema": {"version": "1.0"},
        "alert": {
            "id": id,
            "created": now,
            "updated": now,
            "status": "open",
            "severity": sev,
            // Derived, never taken from the rule: a rule that set its own
            // label could disagree with its own severity, and the App sorts
            // and colours by one of the two.
            "risk_label": risk_label(sev),
            "category": o.category,
            "confidence": o.confidence.clone().unwrap_or_else(|| "medium".into()),
        },
        "detector": {
            "type": "rule",
            "id": rule.id,
            // The rule's own version is not a field the schema gives it, so
            // this is the Agent's: what produced the alert is this build's
            // engine reading that rule.
            "version": env!("CARGO_PKG_VERSION"),
        },
        "summary": {
            "what": summary("what"),
            "why": summary("why"),
            "todo": summary("todo"),
        },
        "technical": {
            "title": o.technical.as_deref().map(|t| fill(t, event))
                .unwrap_or_else(|| format!("{} matched", rule.id)),
            "detail": Value::Null,
        },
        "evidence": {
            "event_ids": [get_path(event, "event.id").cloned().unwrap_or(Value::Null)],
            // A COPY of the event, not a reference: the alert has to still
            // mean something after retention has pruned the event it came
            // from.
            "primary": event,
        },
        "entities": entities(event),
        // Proposals only (D-017). Copied from the rule verbatim — the Agent
        // does not add an action a rule's author did not write.
        "suggested_actions": o.suggested_actions,
        "group": o.group_key.as_deref().map(|k| json!({"key": fill(k, event), "count": 1})),
        "agent": {"id": agent_id},
    })
}

/// The alerts this Agent is holding.
#[derive(Default)]
pub struct Alerts {
    items: Vec<Value>,
    /// `group.key` → alert id, for the alert of that group still wanting
    /// attention. `alertcmd::State::is_open` decides what that means, and the
    /// answer is `open` OR `acknowledged`.
    ///
    /// Acknowledged counts, and that distinction is the whole point: "I have
    /// seen it, I am on it" is not "it is dealt with". Releasing the key on
    /// acknowledgement raised a NEW alert every time the same thing was
    /// re-detected — found by acknowledging the sshd listener, restarting,
    /// and watching a second alert open for the port that had just been
    /// acknowledged. That is the noise acknowledging exists to stop.
    ///
    /// A RESOLVED alert does release it: the thing happened again after
    /// someone said it was handled, and that is news.
    open_groups: HashMap<String, String>,
    next: u64,
    correlations: crate::rules::Correlator,
}

impl Alerts {
    fn new_id(&mut self) -> String {
        self.next += 1;
        // Not a ULID: this Agent has no ULID generator in the lib and the id
        // only has to be unique and ordered within a run. The schema says
        // ULID; `alert-<n>` is visibly not one, which is better than a
        // 26-character string that looks like a ULID and is not.
        format!("alert-{:06}", self.next)
    }

    /// A rule matched. Returns the alert as it now stands, and whether it is
    /// NEW — the caller publishes a new one and updates an existing one.
    pub fn observe(
        &mut self,
        rule: &Rule,
        event: &Value,
        agent_id: &str,
        now: &str,
    ) -> (Value, bool) {
        let key = rule.output.group_key.as_deref().map(|k| fill(k, event));

        if let Some(k) = key.as_deref() {
            if let Some(id) = self.open_groups.get(k).cloned() {
                if let Some(a) = self.items.iter_mut().find(|a| a["alert"]["id"] == id) {
                    let count = a["group"]["count"].as_u64().unwrap_or(1) + 1;
                    a["group"]["count"] = json!(count);
                    a["alert"]["updated"] = json!(now);
                    // Evidence grows to the cap and then stops. The first
                    // hundred events are what a reader needs; keeping the
                    // thousandth and dropping the first would lose the one
                    // that started it.
                    if let Some(ids) = a["evidence"]["event_ids"].as_array_mut() {
                        if ids.len() < EVIDENCE_MAX {
                            ids.push(
                                get_path(event, "event.id").cloned().unwrap_or(Value::Null),
                            );
                        }
                    }
                    return (a.clone(), false);
                }
                // The id was in the index and the alert is gone — evicted, or
                // its status changed without the index being updated. Fall
                // through and make a new one rather than dropping the match.
                self.open_groups.remove(k);
            }
        }

        let id = self.new_id();
        let alert = build(rule, event, agent_id, &id, now);
        if let Some(k) = key {
            self.open_groups.insert(k, id);
        }
        self.items.push(alert.clone());
        self.evict();
        (alert, true)
    }

    /// Drop the oldest non-open alerts once the buffer is full.
    ///
    /// Open ones are never evicted to make room: an alert nobody has looked
    /// at is the whole point of the inbox, and silently discarding it is
    /// worse than refusing to record a new one. If every alert is open the
    /// buffer simply grows — a machine with 500 open alerts has a bigger
    /// problem than memory.
    fn evict(&mut self) {
        if self.items.len() <= ALERTS_MAX {
            return;
        }
        let over = self.items.len() - ALERTS_MAX;
        let mut dropped = 0;
        self.items.retain(|a| {
            let open = a["alert"]["status"] == "open";
            if !open && dropped < over {
                dropped += 1;
                return false;
            }
            true
        });
    }

    /// §1's filters, newest first.
    pub fn query(
        &self,
        status: Option<&str>,
        min_severity: Option<u8>,
        category: Option<&str>,
        limit: usize,
    ) -> Vec<Value> {
        let mut out: Vec<Value> = self
            .items
            .iter()
            .filter(|a| status.is_none_or(|s| a["alert"]["status"] == s))
            .filter(|a| {
                min_severity.is_none_or(|m| {
                    a["alert"]["severity"].as_u64().unwrap_or(0) >= m as u64
                })
            })
            .filter(|a| category.is_none_or(|c| a["alert"]["category"] == c))
            .cloned()
            .collect();
        // By `updated`, not `created`: an old alert that fired again is the
        // one a reader wants at the top.
        out.sort_by(|a, b| {
            b["alert"]["updated"]
                .as_str()
                .unwrap_or("")
                .cmp(a["alert"]["updated"].as_str().unwrap_or(""))
        });
        out.truncate(limit);
        out
    }

    pub fn get(&self, id: &str) -> Option<&Value> {
        self.items.iter().find(|a| a["alert"]["id"] == id)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Write the alerts to the encrypted store.
    ///
    /// One row per alert, keyed by its id, plus a `next_id` row. Not one row
    /// holding the whole list: a single acknowledgement would then rewrite
    /// every alert, and a crash halfway through would lose all of them to
    /// save one.
    ///
    /// `next_id` is persisted rather than derived on load. Deriving it from
    /// the highest id present would reuse an id after the alert holding it
    /// was pruned — and a reused alert id means a triage decision recorded
    /// against the wrong finding, which the audit log would then certify.
    pub fn save(&self, store: &crate::store::ModuleStore<'_>) -> Result<(), crate::store::StoreError> {
        for a in &self.items {
            if let Some(id) = a["alert"]["id"].as_str() {
                store.put(id, a)?;
            }
        }
        store.put("next_id", &json!(self.next))?;
        Ok(())
    }

    /// Read them back. A row that no longer parses is SKIPPED, not fatal:
    /// one unreadable alert must not keep the Agent from starting, and the
    /// count it is missing from is visible in `total_held`.
    pub fn load(store: &crate::store::ModuleStore<'_>) -> Self {
        let mut out = Alerts::default();
        let keys = store.keys().unwrap_or_default();
        for k in keys {
            if k == "next_id" {
                out.next = store.get(&k).ok().flatten().and_then(|v| v.as_u64()).unwrap_or(0);
                continue;
            }
            let Ok(Some(a)) = store.get(&k) else { continue };
            if a["alert"]["id"].as_str().is_none() {
                continue;
            }
            // Same rule as while running: an alert still wanting attention
            // claims its group, which includes an acknowledged one. One the
            // user RESOLVED before the restart does not.
            let wants_attention = a["alert"]["status"]
                .as_str()
                .and_then(crate::alertcmd::State::parse)
                .is_some_and(crate::alertcmd::State::is_open);
            if wants_attention {
                if let Some(g) = a["group"]["key"].as_str() {
                    if let Some(id) = a["alert"]["id"].as_str() {
                        out.open_groups.insert(g.to_string(), id.to_string());
                    }
                }
            }
            out.items.push(a);
        }
        // A stored counter below what is on disk would hand out an id that
        // already exists. Raising it to the highest seen is the safe
        // direction: ids may skip, they may not repeat.
        let highest = out
            .items
            .iter()
            .filter_map(|a| a["alert"]["id"].as_str())
            .filter_map(|i| i.strip_prefix("alert-"))
            .filter_map(|n| n.parse::<u64>().ok())
            .max()
            .unwrap_or(0);
        out.next = out.next.max(highest);
        out
    }

    /// `alerts.set_status`, through `alertcmd`'s own state machine.
    ///
    /// The transition rules live there and are not restated here: `open →
    /// acknowledged → resolved`, any → `false_positive` for a human only.
    pub fn set_status(
        &mut self,
        id: &str,
        action: crate::alertcmd::Action,
        actor: &str,
        now: &str,
    ) -> Result<Value, crate::alertcmd::CmdError> {
        let Some(i) = self.items.iter().position(|a| a["alert"]["id"] == id) else {
            return Err(crate::alertcmd::CmdError::NotFound(id.to_string()));
        };
        let next = crate::alertcmd::apply(&self.items[i], action, actor, now)?;
        // Only a CLOSED alert releases its group key. `is_open` covers
        // `open` and `acknowledged`; see the field's own comment for why
        // acknowledged has to keep it.
        let still_wants_attention = next["alert"]["status"]
            .as_str()
            .and_then(crate::alertcmd::State::parse)
            .is_some_and(crate::alertcmd::State::is_open);
        if !still_wants_attention {
            if let Some(k) = next["group"]["key"].as_str() {
                self.open_groups.remove(k);
            }
        }
        self.items[i] = next.clone();
        Ok(next)
    }
}

/// How many audit records the chain keeps.
///
/// `audit-trail` floors retention at 90 DAYS, not at a record count, and this
/// is not a substitute for that: it is the bound that stops an unbounded log
/// on a machine that never restarts. 20 000 records is far more than 90 days
/// of ordinary use (a write-heavy day produces tens), so the day floor is
/// what actually governs — this only catches the pathological case.
pub const AUDIT_MAX_RECORDS: usize = 20_000;

/// One retention pass over everything the write state holds.
///
/// Returns the `segment_pruned` marker when the audit chain was pruned, so
/// the caller can emit it: retention happening silently is how a user
/// discovers their evidence is gone by needing it.
///
/// Alerts are pruned by `evict` as they arrive — an open alert is never
/// dropped to make room — so this only has the chain to do.
pub fn retain(
    audit: &mut crate::audit::AuditLog,
    store: &crate::store::ModuleStore<'_>,
    now: &str,
) -> Option<Value> {
    let marker = audit.prune_to(AUDIT_MAX_RECORDS, now)?;
    // `rewrite`, not `save`: the surviving records' indices have shifted.
    if let Err(e) = audit.rewrite(store) {
        eprintln!("symbiotd: could not rewrite the pruned audit log: {e}");
    }
    Some(marker)
}

/// Run the ruleset over one batch of events and record what matched.
///
/// Called from the pipeline AFTER the store write, for the same reason
/// publishing is: an alert pointing at an event the history does not have is
/// an alert a reader cannot check.
///
/// Suppression is applied per rule here rather than inside `matches`, because
/// a suppressed match is not a non-match — the rule DID fire and something
/// said to ignore it, and keeping the two apart is what lets `rules.list`
/// ever report "this rule fires constantly and is always suppressed".
pub fn detect(
    alerts: &mut Alerts,
    rules: &crate::rules::RuleSet,
    lists: &dyn crate::rules::ListLookup,
    batch: &[Value],
    agent_id: &str,
    now: &str,
) -> Vec<Value> {
    detect_at(alerts, rules, lists, batch, agent_id, now, Some(Instant::now()))
}

/// The live path uses processing time. Replay supplies an event-relative clock;
/// an invalid replay timestamp passes None and cannot satisfy a timed rule.
pub fn detect_at(
    alerts: &mut Alerts,
    rules: &crate::rules::RuleSet,
    lists: &dyn crate::rules::ListLookup,
    batch: &[Value],
    agent_id: &str,
    now: &str,
    observed_at: Option<Instant>,
) -> Vec<Value> {
    let mut out = Vec::new();
    for event in batch {
        let category = get_path(event, "event.category")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        for rule in rules.candidates(category) {
            // `label_candidate` rules store a suggestion and never alert
            // (rules-engine behaviour 6).
            if rule.mode != crate::rules::Mode::Alert {
                continue;
            }
            if !crate::rules::lookup_lists_available(rule, lists) {
                continue;
            }
            if !crate::rules::matches(&rule.match_, event, lists) {
                continue;
            }
            if rule
                .suppress
                .iter()
                .any(|c| crate::rules::matches(c, event, lists))
            {
                continue;
            }
            if let Some(correlation) = &rule.correlate {
                let Some(when) = observed_at else { continue };
                // JSON tuple encoding keeps rule IDs and missing group fields
                // distinct without relying on separator characters in input.
                let group: Vec<Value> = correlation.group_by.iter()
                    .map(|path| get_path(event, path).cloned().unwrap_or(Value::Null))
                    .collect();
                let tuple = json!([rule.id, correlation.group_by, correlation.window,
                    correlation.count_gte, correlation.distinct, group]).to_string();
                let distinct = correlation.distinct.as_ref()
                    .and_then(|path| get_path(event, path))
                    .filter(|value| !value.is_null())
                    .map(Value::to_string);
                if !alerts.correlations.observe(tuple, correlation, distinct, when) {
                    continue;
                }
            }
            let (alert, is_new) = alerts.observe(rule, event, agent_id, now);
            // Only a NEW alert is published. A dedupe bumps a count, and
            // pushing that to every subscriber would make a looping script
            // re-render the inbox hundreds of times a second.
            if is_new {
                out.push(alert);
            }
        }
    }
    out
}
