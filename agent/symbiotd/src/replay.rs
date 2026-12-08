//! Deterministic, bounded replay through the same alert evaluator used by live events.
use crate::alert::{self, Alerts};
use crate::rules::{Condition, Rule, RuleSet};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub const MAX_EVENTS: u64 = 100;
pub const MAX_INPUT_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_EVENT_BYTES: usize = 32 * 1024;
pub const MAX_RULES: usize = 100;
pub const MAX_OUTPUT_ALERTS: usize = 100;

fn timestamp_millis(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    if bytes.len() < 20 || bytes[4] != b'-' || bytes[7] != b'-'
        || bytes[10] != b'T' || bytes[13] != b':' || bytes[16] != b':'
        || *bytes.last()? != b'Z' { return None; }
    let digits = |start: usize, end: usize| -> Option<i64> {
        let part = bytes.get(start..end)?;
        if !part.iter().all(u8::is_ascii_digit) { return None; }
        std::str::from_utf8(part).ok()?.parse().ok()
    };
    let year = digits(0, 4)?;
    let month = digits(5, 7)?;
    let day = digits(8, 10)?;
    let hour = digits(11, 13)?;
    let minute = digits(14, 16)?;
    let second = digits(17, 19)?;
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1970..=9999).contains(&year) || !(1..=12).contains(&month)
        || day < 1 || day > days_in_month[(month - 1) as usize]
        || hour > 23 || minute > 59 || second > 59 { return None; }
    let fraction = &bytes[19..bytes.len() - 1];
    let millis = if fraction.is_empty() { 0 } else {
        if fraction.len() < 2 || fraction[0] != b'.'
            || !fraction[1..].iter().all(u8::is_ascii_digit) { return None; }
        let mut value = 0i64;
        for digit in fraction[1..].iter().take(3) { value = value * 10 + (digit - b'0') as i64; }
        for _ in fraction.len().saturating_sub(1)..3 { value *= 10; }
        value
    };
    let adjusted_year = year - i64::from(month <= 2);
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year - era * 400;
    let shifted_month = month + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
    let year_day = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let unix_days = era * 146_097 + year_day - 719_468;
    Some((((unix_days * 24 + hour) * 60 + minute) * 60 + second) * 1_000 + millis)
}

fn bounded_rules(rules: &RuleSet) -> RuleSet {
    let mut selected: Vec<Rule> = rules.rules.iter().filter(|r| r.enabled).cloned().collect();
    for rule in &mut selected {
        for text in rule.output.summary.values_mut() {
            if text.len() > 512 {
                *text = text.chars().take(128).collect();
            }
        }
        if let Some(text) = rule.output.technical.as_mut() {
            if text.len() > 1024 {
                *text = text.chars().take(256).collect();
            }
        }
        if let Some(text) = rule.output.group_key.as_mut() {
            if text.len() > 512 {
                *text = text.chars().take(128).collect();
            }
        }
        if rule.output.suggested_actions.len() > 16 {
            rule.output.suggested_actions.truncate(16);
        }
        if serde_json::to_vec(&rule.output.suggested_actions).map_or(true, |v| v.len() > 4096) {
            rule.output.suggested_actions.clear();
        }
    }
    RuleSet::new(selected, Vec::new())
}

fn uses_lookup_condition(condition: &Condition) -> bool {
    match condition {
        Condition::All { all } => all.iter().any(uses_lookup_condition),
        Condition::Any { any } => any.iter().any(uses_lookup_condition),
        Condition::Not { not } => uses_lookup_condition(not),
        Condition::Leaf(leaf) => leaf.op == "in_list",
    }
}

fn uses_lookup(rule: &Rule) -> bool {
    uses_lookup_condition(&rule.match_) || rule.suppress.iter().any(uses_lookup_condition)
}

pub fn replay(
    events_newest_first: &[Value],
    source_truncated: bool,
    rules: &RuleSet,
    agent_id: &str,
) -> Value {
    let empty = HashMap::<String, Vec<String>>::new();
    replay_with_lists(events_newest_first, source_truncated, rules, &empty, None, agent_id)
}

pub fn replay_with_lists(
    events_newest_first: &[Value],
    source_truncated: bool,
    rules: &RuleSet,
    lists: &dyn crate::rules::ListLookup,
    list_digest: Option<&str>,
    agent_id: &str,
) -> Value {
    let candidate_event_count = events_newest_first.len().min(MAX_EVENTS as usize);
    let mut events: Vec<Value> = events_newest_first
        .iter()
        .take(MAX_EVENTS as usize)
        .cloned()
        .collect();
    events.reverse();
    let replay_rules = bounded_rules(rules);
    let active_rule_count = replay_rules.enabled_count();
    let list_rule_count = replay_rules.rules.iter().filter(|r| r.enabled && uses_lookup(r)).count();
    let evaluated_rules = RuleSet::new(
        replay_rules.rules.iter().filter(|rule| crate::rules::lookup_lists_available(rule, lists)).cloned().collect(),
        Vec::new(),
    );
    let evaluated_list_rule_count = evaluated_rules.rules.iter().filter(|rule| rule.enabled && uses_lookup(rule)).count();
    let correlation_rule_count = evaluated_rules
        .rules
        .iter()
        .filter(|r| r.enabled && r.correlate.is_some())
        .count();
    let fingerprint = json!({"events":events.iter().map(|e| e["event"]["id"].clone()).collect::<Vec<_>>(),"rules":replay_rules.rules,"list_digest":if list_rule_count > 0 { list_digest } else { None }});
    let fingerprint_bytes = serde_json::to_vec(&fingerprint).unwrap_or_default();
    let run_id = format!("sha256:{:x}", Sha256::digest(fingerprint_bytes));
    let mut local = Alerts::default();
    let mut processed = 0usize;
    let mut generated_count = 0usize;
    let mut oversized_events = 0usize;
    let mut summaries = Vec::new();
    let mut output_truncated = false;
    let clock_base = Instant::now();
    let mut first_timestamp = None;
    let mut last_timestamp = None;
    let mut correlation_skipped_event_count = 0usize;
    for event in &events {
        if serde_json::to_vec(event).map_or(true, |v| v.len() > MAX_EVENT_BYTES) {
            oversized_events += 1;
            if correlation_rule_count > 0 { correlation_skipped_event_count += 1; }
            continue;
        }
        let at = event["@timestamp"].as_str().unwrap_or("unknown");
        let timestamp = timestamp_millis(at);
        let clock = match timestamp {
            Some(ms) if last_timestamp.is_none_or(|last| ms >= last) => {
                let base = *first_timestamp.get_or_insert(ms);
                clock_base.checked_add(Duration::from_millis((ms - base) as u64))
            }
            _ => None,
        };
        if clock.is_none() && correlation_rule_count > 0 {
            correlation_skipped_event_count += 1;
        }
        if let Some(ms) = timestamp {
            last_timestamp = Some(last_timestamp.map_or(ms, |last: i64| last.max(ms)));
        }
        let created = alert::detect_at(
            &mut local,
            &evaluated_rules,
            lists,
            std::slice::from_ref(event),
            agent_id,
            at,
            clock,
        );
        generated_count = generated_count.saturating_add(created.len());
        for item in created {
            if summaries.len() >= MAX_OUTPUT_ALERTS {
                output_truncated = true;
                continue;
            }
            let what = item["summary"]["what"]
                .as_str()
                .unwrap_or("A rule matched retained event data.");
            summaries.push(json!({
                "id": item["alert"]["id"], "rule_id": item["detector"]["id"],
                "severity": item["alert"]["severity"], "category": item["alert"]["category"],
                "what": what.chars().take(512).collect::<String>(),
                "first_event_id": item["evidence"]["event_ids"].as_array().and_then(|a|a.first()).cloned().unwrap_or(Value::Null)
            }));
        }
        processed += 1;
    }
    json!({
        "run_id":run_id, "event_count":processed, "candidate_event_count":candidate_event_count,
        "active_rule_count":active_rule_count, "evaluated_rule_count":evaluated_rules.enabled_count(),
        "list_rule_count":list_rule_count, "list_generation_digest":if list_rule_count > 0 { list_digest } else { None }, "list_evaluation":if list_rule_count == 0 { "not_needed" } else if evaluated_list_rule_count == list_rule_count { "applied" } else if evaluated_list_rule_count > 0 { "partial" } else { "unavailable" },
        "correlation_rule_count":correlation_rule_count, "correlation_evaluation":if correlation_skipped_event_count > 0 { "partial" } else { "applied" },
        "correlation_skipped_event_count":correlation_skipped_event_count, "generated_alert_count":generated_count,
        "alerts":summaries, "input_truncated":source_truncated || events_newest_first.len() > MAX_EVENTS as usize || oversized_events > 0,
        "oversized_event_count":oversized_events, "output_truncated":output_truncated,
        "side_effects":false, "mode":"retained_event_replay"
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rules() -> RuleSet {
        let yaml = r#"
- id: replay.curl
  category: process
  match: { field: process.name, op: eq, value: curl }
  output:
    severity: 4
    category: intrusion
    summary:
      what: "Review {process.name}."
"#;
        let (parsed, disabled) = crate::rules::parse_rules(yaml, "replay.yaml");
        assert!(disabled.is_empty());
        RuleSet::new(parsed, disabled)
    }
    #[test]
    fn replay_timestamp_parser_rejects_invalid_calendar_dates() {
        assert_eq!(timestamp_millis("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(timestamp_millis("1970-01-01T00:00:00.250Z"), Some(250));
        assert_eq!(timestamp_millis("2026-02-29T00:00:00Z"), None);
        assert_eq!(timestamp_millis("2024-02-29T00:00:00Z"), Some(1_709_164_800_000));
        assert_eq!(timestamp_millis("2026-10-20T10:00:00+02:00"), None);
    }

    #[test]
    fn replay_identity_changes_when_a_match_condition_changes() {
        let baseline = rules();
        let altered_yaml = r#"
- id: replay.curl
  category: process
  match: { field: process.name, op: eq, value: wget }
  output: { severity: 4, category: intrusion }
"#;
        let (parsed, disabled) = crate::rules::parse_rules(altered_yaml, "changed.yaml");
        assert!(disabled.is_empty(), "{disabled:?}");
        let altered = RuleSet::new(parsed, disabled);
        let events = vec![json!({"@timestamp":"2026-10-20T10:00:00Z",
            "event":{"id":"e-1","category":"process"},"process":{"name":"curl"}})];
        assert_ne!(replay(&events, false, &baseline, "agent-test")["run_id"],
            replay(&events, false, &altered, "agent-test")["run_id"]);
    }

    #[test]
    fn replay_does_not_guess_when_named_lists_are_unavailable() {
        let yaml = r#"
- id: list.match
  category: process
  match: { field: destination.ip, op: in_list, value: known_ips }
  output: { severity: 3, category: intrusion }
- id: list.suppress
  category: process
  match: { field: process.name, op: eq, value: curl }
  suppress:
    - { field: destination.ip, op: in_list, value: allowed_ips }
  output: { severity: 3, category: intrusion }
- id: plain.match
  category: process
  match: { field: process.name, op: eq, value: curl }
  output: { severity: 3, category: intrusion }
"#;
        let (parsed, disabled) = crate::rules::parse_rules(yaml, "lists.yaml");
        assert!(disabled.is_empty(), "{disabled:?}");
        let rules = RuleSet::new(parsed, disabled);
        let events = vec![json!({"@timestamp":"2026-10-20T10:00:00Z",
            "event":{"id":"e-1","category":"process"},
            "process":{"name":"curl"},"destination":{"ip":"203.0.113.9"}})];
        let first = replay(&events, false, &rules, "agent-test");
        let second = replay(&events, false, &rules, "agent-test");
        assert_eq!(first, second);
        assert_eq!(first["active_rule_count"], 3);
        assert_eq!(first["evaluated_rule_count"], 1);
        assert_eq!(first["list_rule_count"], 2);
        assert_eq!(first["list_evaluation"], "unavailable");
        assert_eq!(first["generated_alert_count"], 1);
        assert_eq!(first["alerts"][0]["rule_id"], "plain.match");
        assert_eq!(events[0]["process"]["name"], "curl");
        let catalog = crate::lookup_catalog::Catalog::default()
            .updated("known_ips", "ip", &["203.0.113.9".into()], false).unwrap()
            .updated("allowed_ips", "ip", &[], false).unwrap();
        let service = catalog.service();
        let applied = replay_with_lists(&events, false, &rules, &service, Some(&catalog.digest()), "agent-test");
        assert_eq!(applied["list_evaluation"], "applied");
        assert_eq!(applied["evaluated_rule_count"], 3);
        assert_eq!(applied["generated_alert_count"], 3);
        assert_ne!(applied["run_id"], first["run_id"]);
        let allowed = catalog.updated("allowed_ips", "ip", &["203.0.113.9".into()], false).unwrap();
        let suppressed = replay_with_lists(&events, false, &rules, &allowed.service(), Some(&allowed.digest()), "agent-test");
        assert_eq!(suppressed["generated_alert_count"], 2);
        assert_ne!(suppressed["run_id"], applied["run_id"]);
    }

    #[test]
    fn decoder_replay_is_deterministic_and_side_effect_free() {
        let rules = rules();
        let events = vec![
            json!({"@timestamp":"2026-10-20T10:00:00Z","event":{"id":"e-1","category":"process"},"process":{"name":"curl"}}),
        ];
        let before = events.clone();
        let a = replay(&events, false, &rules, "agent-test");
        let b = replay(&events, false, &rules, "agent-test");
        assert_eq!(a, b);
        assert_eq!(a["generated_alert_count"], 1);
        assert_eq!(a["alerts"][0]["what"], "Review curl.");
        assert_eq!(a["alerts"][0]["rule_id"], "replay.curl");
        assert_eq!(a["side_effects"], false);
        assert_eq!(events, before);
    }

    #[test]
    fn replay_evaluates_correlation_rules_at_the_threshold() {
        let yaml = r#"
- id: dns.flood
  category: dns
  match: { field: dns.question.name, op: exists }
  correlate:
    group_by: [process.executable]
    window: 30s
    count_gte: 3
  output: { severity: 3, category: intrusion }
"#;
        let (parsed, disabled) = crate::rules::parse_rules(yaml, "replay-correlation.yaml");
        assert!(disabled.is_empty(), "{disabled:?}");
        let rules = RuleSet::new(parsed, disabled);
        let event = |id: &str| {
            json!({
                "@timestamp":"2026-10-20T10:00:00Z",
                "event":{"id":id,"category":"dns"},
                "dns":{"question":{"name":"example.test"}},
                "process":{"executable":"/usr/bin/curl"}
            })
        };
        let events = vec![event("e-3"), event("e-2"), event("e-1")];
        let first = replay(&events, false, &rules, "agent-test");
        let second = replay(&events, false, &rules, "agent-test");
        assert_eq!(first, second);
        assert_eq!(first["correlation_rule_count"], 1);
        assert_eq!(first["correlation_evaluation"], "applied");
        assert_eq!(first["generated_alert_count"], 1);
        assert_eq!(first["event_count"], 3);
        assert_eq!(first["side_effects"], false);
        assert_eq!(first["side_effects"], false);
    }

    #[test]
    fn correlation_replay_honors_windows_groups_and_distinct_values() {
        let yaml = r#"
- id: dns.distinct
  category: dns
  match: { field: dns.question.name, op: exists }
  correlate:
    group_by: [process.executable]
    window: 30s
    count_gte: 2
    distinct: dns.question.name
  output: { severity: 3, category: intrusion }
"#;
        let (parsed, disabled) = crate::rules::parse_rules(yaml, "distinct.yaml");
        assert!(disabled.is_empty(), "{disabled:?}");
        let rules = RuleSet::new(parsed, disabled);
        let event = |id: &str, second: u8, exe: &str, name: &str| json!({
            "@timestamp":format!("2026-10-20T10:00:{second:02}Z"),
            "event":{"id":id,"category":"dns"},
            "dns":{"question":{"name":name}},
            "process":{"executable":exe}
        });
        // Newest first is the retained-store contract.
        let events = vec![
            event("e-7", 36, "curl", "c.test"),
            event("e-6", 35, "curl", "b.test"),
            event("e-5", 34, "wget", "b.test"),
            event("e-4", 33, "wget", "a.test"),
            event("e-3", 31, "curl", "a.test"),
            event("e-2", 1, "curl", "a.test"),
            event("e-1", 0, "curl", "a.test"),
        ];
        let result = replay(&events, false, &rules, "agent-test");
        // The first curl window expires; its repeated name never counts as a
        // second distinct value. Wget and the later curl window fire once each.
        assert_eq!(result["generated_alert_count"], 2);
        assert_eq!(result["correlation_evaluation"], "applied");
        assert_eq!(result["correlation_skipped_event_count"], 0);
    }

    #[test]
    fn correlation_replay_marks_invalid_or_out_of_order_times_partial() {
        let yaml = r#"
- id: dns.repeat
  category: dns
  match: { field: dns.question.name, op: exists }
  correlate: { group_by: [process.executable], window: 30s, count_gte: 2 }
  output: { severity: 3, category: intrusion }
"#;
        let (parsed, disabled) = crate::rules::parse_rules(yaml, "time.yaml");
        assert!(disabled.is_empty(), "{disabled:?}");
        let rules = RuleSet::new(parsed, disabled);
        let event = |id: &str, at: &str| json!({
            "@timestamp":at,"event":{"id":id,"category":"dns"},
            "dns":{"question":{"name":"example.test"}},"process":{"executable":"curl"}
        });
        let result = replay(&[
            event("e-3", "2026-10-20T09:59:59Z"),
            event("e-2", "2026-10-20T10:00:01Z"),
            event("e-1", "invalid"),
        ], false, &rules, "agent-test");
        assert_eq!(result["correlation_evaluation"], "partial");
        assert_eq!(result["correlation_skipped_event_count"], 2);
        assert_eq!(result["generated_alert_count"], 0);
    }

    #[test]
    fn live_detection_waits_for_correlation_threshold() {
        let yaml = r#"
- id: dns.repeat
  category: dns
  match: { field: dns.question.name, op: exists }
  correlate: { group_by: [process.executable], window: 30s, count_gte: 3 }
  output: { severity: 3, category: intrusion }
"#;
        let (parsed, disabled) = crate::rules::parse_rules(yaml, "live.yaml");
        assert!(disabled.is_empty(), "{disabled:?}");
        let rules = RuleSet::new(parsed, disabled);
        let mut alerts = Alerts::default();
        let lists = HashMap::new();
        for n in 1..=3 {
            let event = json!({"event":{"id":format!("e-{n}"),"category":"dns"},
                "dns":{"question":{"name":"example.test"}},"process":{"executable":"curl"}});
            let created = alert::detect(&mut alerts, &rules, &lists, &[event], "agent-test", "2026-10-20T10:00:00Z");
            assert_eq!(created.len(), usize::from(n == 3));
        }
    }

    #[test]
    fn replay_skips_an_oversized_event_and_reports_incomplete_coverage() {
        let rules = rules();
        let events = vec![
            json!({"@timestamp":"2026-10-20T10:00:00Z","event":{"id":"huge","category":"process"},"process":{"name":"x".repeat(MAX_EVENT_BYTES+1)}}),
        ];
        let result = replay(&events, false, &rules, "agent-test");
        assert_eq!(result["event_count"], 0);
        assert_eq!(result["oversized_event_count"], 1);
        assert_eq!(result["input_truncated"], true);
    }
}
