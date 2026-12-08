//! `03-agent/03-event-pipeline/rules-engine`, the eight increment-1 tests.

use serde_json::json;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use symbiotd::rules::*;

fn ev(category: &str, extra: serde_json::Value) -> serde_json::Value {
    let mut e = json!({
        "@timestamp": "2026-10-08T00:00:00Z",
        "event": {"id": "01ABC", "category": category, "type": "start",
                  "kind": "event", "action": "exec", "module": "test"},
    });
    merge(&mut e, extra);
    e
}

fn merge(a: &mut serde_json::Value, b: serde_json::Value) {
    match (a, b) {
        (serde_json::Value::Object(x), serde_json::Value::Object(y)) => {
            for (k, v) in y {
                merge(x.entry(k).or_insert(serde_json::Value::Null), v);
            }
        }
        (a, b) => *a = b,
    }
}

const GOOD: &str = r#"
- id: net.unknown_port
  category: network
  match:
    all:
      - { field: destination.port, op: gt, value: 1024 }
      - { field: process.name, op: ne, value: "ssh" }
  output:
    severity: 4
    category: intrusion
    summary:
      what: "{{process.name}} is connecting to {{destination.ip}}."
      why: "Uncommon ports hide traffic."
      todo: "Check the program."
    group_key: "{{rule.id}}:{{process.name}}:{{destination.ip}}"
"#;

// ------------------------------------- 1. invalid_rule_disabled_visible

#[test]
fn invalid_rule_disabled_visible() {
    let yaml = r#"
- id: good.rule
  match: { field: process.name, op: eq, value: curl }
  output: { severity: 3, category: intrusion }
- id: bad.operator
  match: { field: process.name, op: sortof, value: curl }
  output: { severity: 3, category: intrusion }
- id: bad.regex
  match: { field: process.name, op: regex, value: "([unclosed" }
  output: { severity: 3, category: intrusion }
- id: bad.severity
  match: { field: process.name, op: eq, value: curl }
  output: { severity: 9, category: intrusion }
"#;
    let (ok, bad) = parse_rules(yaml, "rules.d/test.yml");
    // One bad rule does not take the file down: the operator's other rules
    // are the ones protecting the machine right now.
    assert_eq!(ok.len(), 1, "{:?}", ok.iter().map(|r| &r.id).collect::<Vec<_>>());
    assert_eq!(ok[0].id, "good.rule");

    // Each failure is listed WITH its id and a reason naming the problem, or
    // `rules.list` cannot tell the operator which rule to fix.
    assert_eq!(bad.len(), 3, "{bad:?}");
    let by: HashMap<&str, &str> =
        bad.iter().map(|d| (d.id.as_str(), d.error.as_str())).collect();
    assert!(by["bad.operator"].contains("sortof"), "{by:?}");
    assert!(by["bad.regex"].to_lowercase().contains("regex"), "{by:?}");
    assert!(by["bad.severity"].contains('9'), "{by:?}");

    // An unknown operator is REFUSED, not treated as never-matching: a
    // condition that silently matches nothing is a rule the operator
    // believes is protecting them.
    assert!(!ok.iter().any(|r| r.id == "bad.operator"));

    // Broken YAML reports the LINE, which is the whole reason for a real parser.
    let (ok2, bad2) = parse_rules("- id: x\n  match: { field\n", "rules.d/broken.yml");
    assert!(ok2.is_empty());
    assert!(bad2[0].error.contains("line"), "{:?}", bad2[0].error);
}

// ------------------------------------------------------- 2. category_index

#[test]
fn category_index() {
    let yaml = format!(
        "{GOOD}\n- id: proc.any\n  match: {{ field: process.name, op: exists }}\n  \
         output: {{ severity: 1, category: intrusion }}\n\
         - id: file.only\n  category: file\n  match: {{ field: file.path, op: exists }}\n  \
         output: {{ severity: 1, category: intrusion }}\n"
    );
    let (ok, bad) = parse_rules(&yaml, "f.yml");
    assert!(bad.is_empty(), "{bad:?}");
    let set = RuleSet::new(ok, bad);

    // A network event sees the network rule and the category-less one, and
    // NOT the file rule. Behaviour 2 is where the throughput budget is won:
    // 500 rules only cost anything if every one is tried.
    let ids: Vec<&str> = set.candidates("network").iter().map(|r| r.id.as_str()).collect();
    assert!(ids.contains(&"net.unknown_port"), "{ids:?}");
    assert!(ids.contains(&"proc.any"), "{ids:?}");
    assert!(!ids.contains(&"file.only"), "{ids:?}");

    // A category nobody wrote a rule for still sees the category-less rules
    // rather than nothing.
    let ids: Vec<&str> = set.candidates("dns").iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["proc.any"]);

    // A disabled rule is in no index at all.
    let (ok, bad) = parse_rules(
        "- id: off\n  enabled: false\n  match: { field: a, op: exists }\n  output: { severity: 1, category: intrusion }\n",
        "f.yml",
    );
    let set = RuleSet::new(ok, bad);
    assert_eq!(set.enabled_count(), 0);
    assert!(set.candidates("network").is_empty());
}

// --------------------------------------------- 3. alert_created_from_template

#[test]
fn alert_created_from_template() {
    let (ok, _) = parse_rules(GOOD, "f.yml");
    let r = &ok[0];
    let lists = HashMap::new();
    let e = ev("network", json!({"process": {"name": "curl"},
                                 "destination": {"ip": "91.207.4.18", "port": 4242}}));
    assert!(matches(&r.match_, &e, &lists));

    assert_eq!(
        render(&r.output.summary["what"], &e, &r.id),
        "curl is connecting to 91.207.4.18."
    );

    // Behaviour 3: a MISSING field renders as `unknown`, not as leftover
    // braces — a user reads `{{process.name}}` as a broken alert.
    let bare = ev("network", json!({"destination": {"ip": "1.2.3.4", "port": 99}}));
    assert_eq!(
        render(&r.output.summary["what"], &bare, &r.id),
        "unknown is connecting to 1.2.3.4."
    );

    // An unterminated placeholder is left alone rather than eating the rest
    // of the sentence.
    assert_eq!(render("a {{b", &e, &r.id), "a {{b");

    // ssh is excluded by the rule, so the AND really is an AND.
    let ssh = ev("network", json!({"process": {"name": "ssh"},
                                   "destination": {"ip": "1.2.3.4", "port": 2222}}));
    assert!(!matches(&r.match_, &ssh, &lists));
}

// ------------------------------------------------- 4. dedup_by_group_key

#[test]
fn dedup_by_group_key() {
    let (ok, _) = parse_rules(GOOD, "f.yml");
    let r = &ok[0];
    let a = ev("network", json!({"process": {"name": "curl"},
                                 "destination": {"ip": "91.207.4.18", "port": 4242}}));
    let b = ev("network", json!({"process": {"name": "curl"},
                                 "destination": {"ip": "91.207.4.18", "port": 9999}}));
    let c = ev("network", json!({"process": {"name": "curl"},
                                 "destination": {"ip": "8.8.8.8", "port": 4242}}));

    // The same program to the same host groups, even on a different port —
    // that is what the template selects.
    assert_eq!(group_key(r, &a), group_key(r, &b));
    // A different destination does NOT group, or unrelated findings merge.
    assert_ne!(group_key(r, &a), group_key(r, &c));
    assert_eq!(group_key(r, &a), "net.unknown_port:curl:91.207.4.18");

    // No template: one alert per event rather than everything from a rule
    // collapsing into one.
    let (ok2, _) = parse_rules(
        "- id: no.key\n  match: { field: a, op: exists }\n  output: { severity: 1, category: intrusion }\n",
        "f.yml",
    );
    let k1 = group_key(&ok2[0], &a);
    let mut other = a.clone();
    other["event"]["id"] = json!("01XYZ");
    assert_ne!(k1, group_key(&ok2[0], &other));

    assert_eq!(MAX_EVIDENCE, 100);
}

// ------------------------------------------------- 5. correlation_windows

#[test]
fn correlation_windows() {
    let (ok, bad) = parse_rules(
        r#"
- id: dns.flood
  category: dns
  match: { field: dns.question.name, op: exists }
  correlate:
    group_by: [process.executable]
    window: 30s
    count_gte: 3
  output: { severity: 3, category: intrusion }
"#,
        "f.yml",
    );
    assert!(bad.is_empty(), "{bad:?}");
    let c = ok[0].correlate.clone().unwrap();
    let mut corr = Correlator::new(10);
    let t0 = Instant::now();

    // Fires ON the threshold, not before it.
    assert!(!corr.observe("curl".into(), &c, None, t0));
    assert!(!corr.observe("curl".into(), &c, None, t0));
    assert!(corr.observe("curl".into(), &c, None, t0));
    // And fires ONCE: the window resets, so the next hit starts a fresh count
    // rather than firing on every subsequent event.
    assert!(!corr.observe("curl".into(), &c, None, t0));

    // Per group_by tuple: another program has its own count.
    assert!(!corr.observe("wget".into(), &c, None, t0));

    // Re-arms after the window passes.
    let later = t0 + Duration::from_secs(31);
    assert!(!corr.observe("curl".into(), &c, None, later));
    assert!(!corr.observe("curl".into(), &c, None, later));
    assert!(corr.observe("curl".into(), &c, None, later));

    // distinct counts VALUES, not hits: the same name a hundred times is one
    // distinct name, which is the difference between a flood and a loop.
    let dc = Correlate {
        group_by: vec!["process.executable".into()],
        window: "30s".into(),
        count_gte: Some(2),
        distinct: Some("dns.question.name".into()),
    };
    let mut d = Correlator::new(10);
    assert!(!d.observe("x".into(), &dc, Some("a.com".into()), t0));
    assert!(!d.observe("x".into(), &dc, Some("a.com".into()), t0));
    assert!(d.observe("x".into(), &dc, Some("b.com".into()), t0));

    // Capped, oldest evicted. Unbounded state is how a long-running Agent
    // becomes the thing that takes the machine down.
    let mut cap = Correlator::new(2);
    for i in 0..5 {
        cap.observe(format!("t{i}"), &c, None, t0);
    }
    assert_eq!(cap.len(), 2);
    assert_eq!(MAX_CORRELATION_TUPLES, 100_000);

    // A window that is not a duration disables its rule rather than
    // defaulting to five minutes behind the operator's back.
    let (_, bad) = parse_rules(
        "- id: w\n  match: { field: a, op: exists }\n  correlate: { group_by: [a], window: soon, count_gte: 2 }\n  output: { severity: 1, category: intrusion }\n",
        "f.yml",
    );
    assert!(bad[0].error.contains("window"), "{:?}", bad[0].error);
    assert_eq!(parse_window("0s"), None, "a zero window would fire on every event");
}

// -------------------------------------------------------- 6. suppression

#[test]
fn suppression() {
    let (ok, bad) = parse_rules(
        r#"
- id: net.port
  category: network
  match: { field: destination.port, op: gt, value: 1024 }
  suppress:
    - { field: process.name, op: in, value: [syncthing, torrent] }
    - { field: destination.ip, op: cidr, value: ["10.0.0.0/8", "192.168.0.0/16"] }
  output: { severity: 3, category: intrusion }
"#,
        "f.yml",
    );
    assert!(bad.is_empty(), "{bad:?}");
    let r = &ok[0];
    let lists = HashMap::new();
    let hit = |p: &str, ip: &str| {
        let e = ev("network", json!({"process": {"name": p},
                                     "destination": {"ip": ip, "port": 5000}}));
        let m = matches(&r.match_, &e, &lists);
        let s = r.suppress.iter().any(|c| matches(c, &e, &lists));
        (m, s)
    };

    // Matches and is NOT suppressed.
    assert_eq!(hit("curl", "91.207.4.18"), (true, false));
    // Matched, then suppressed by name.
    assert_eq!(hit("syncthing", "91.207.4.18"), (true, true));
    // Matched, then suppressed by CIDR.
    assert_eq!(hit("curl", "10.1.2.3"), (true, true));
    assert_eq!(hit("curl", "192.168.1.5"), (true, true));
    // A near-miss address is NOT suppressed — an over-broad prefix is how an
    // allowlist silently swallows real findings.
    assert_eq!(hit("curl", "11.0.0.1"), (true, false));
    assert_eq!(hit("curl", "193.168.1.5"), (true, false));
}

// --------------------------------------- 7. hot_reload_and_ai_disabled

#[test]
fn hot_reload_and_ai_disabled() {
    // Behaviour 9: an AI-authored rule is saved DISABLED. A rule a model
    // wrote must not start matching before a human has read it (P3).
    let (ok, bad) = parse_rules(
        r#"
- id: ai.drafted
  enabled: false
  created_by: copilot
  match: { field: process.name, op: eq, value: curl }
  output: { severity: 3, category: intrusion }
- id: human.rule
  created_by: human
  match: { field: process.name, op: eq, value: wget }
  output: { severity: 3, category: intrusion }
"#,
        "f.yml",
    );
    assert!(bad.is_empty(), "{bad:?}");
    let ai = ok.iter().find(|r| r.id == "ai.drafted").unwrap();
    let human = ok.iter().find(|r| r.id == "human.rule").unwrap();
    assert!(!ai.enabled, "an AI-authored rule must arrive disabled");
    assert_eq!(ai.created_by.as_deref(), Some("copilot"));
    // A rule with no explicit `enabled` defaults to ON, so the AI case is a
    // real decision rather than a side effect of the default.
    assert!(human.enabled);

    let set = RuleSet::new(ok, Vec::new());
    let ids: Vec<&str> = set.candidates("process").iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["human.rule"], "a disabled rule must not be evaluated");

    // Hot reload is replacing the set: parsing is pure, so a new RuleSet is
    // the whole operation and nothing needs a restart.
    let (ok2, _) = parse_rules(GOOD, "f.yml");
    let set2 = RuleSet::new(ok2, Vec::new());
    assert_eq!(set2.enabled_count(), 1);
    assert!(!set2.candidates("network").is_empty());
}

// ----------------------------------------------------- 8. rules_throughput

#[test]
fn rules_throughput() {
    // Behaviour 10's shape: 500 rules, 5,000 events. The budget is CPU
    // percentage on the target machine, which a unit test cannot measure, so
    // what this pins is the thing the budget depends on — that the category
    // index keeps the candidate set small, and that evaluation is linear.
    let mut yaml = String::new();
    for i in 0..500 {
        let cat = ["network", "process", "file", "dns"][i % 4];
        yaml.push_str(&format!(
            "- id: r{i}\n  category: {cat}\n  match: {{ field: destination.port, op: gt, value: {} }}\n  output: {{ severity: 2, category: intrusion }}\n",
            1000 + i
        ));
    }
    let (ok, bad) = parse_rules(&yaml, "many.yml");
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(ok.len(), 500);
    let set = RuleSet::new(ok, Vec::new());

    // A quarter of the rules, not all of them. Without the index this is 500
    // evaluations per event and the budget is gone before any matching work.
    let cands = set.candidates("network");
    assert_eq!(cands.len(), 125, "the index must cut the candidate set");

    let lists = HashMap::new();
    let e = ev("network", json!({"destination": {"ip": "1.2.3.4", "port": 1200}}));
    let t = std::time::Instant::now();
    let mut hits = 0u64;
    for _ in 0..5_000 {
        for r in &cands {
            if matches(&r.match_, &e, &lists) {
                hits += 1;
            }
        }
    }
    let el = t.elapsed();
    assert!(hits > 0, "the loop must actually match something");
    // 5,000 events x 125 candidates. Generous, because CI machines vary; it
    // fails if evaluation becomes accidentally quadratic, which is the
    // regression worth catching here.
    assert!(el < Duration::from_secs(10), "625k evaluations took {el:?}");
    eprintln!("625,000 evaluations in {el:?} ({hits} matches)");
}

/// CIDR edges the suppression test above does not reach.
///
/// Every prefix there is byte-aligned (/8, /16), so a `cidr_match` that
/// compared only whole bytes passed it — and so did one that matched across
/// address families. Both mutations survived until these existed.
#[test]
fn cidr_matching_handles_odd_prefixes_and_refuses_cross_family() {
    // Sub-byte prefix. 10.0.0.0/12 covers 10.0.0.0 - 10.15.255.255, so the
    // boundary falls inside the second octet: .15 is in, .16 is out, and they
    // differ only in the fourth bit. I first asserted .16 was inside — the
    // code was right and the arithmetic in my head was not.
    assert!(cidr_match("10.15.255.254", "10.0.0.0/12"));
    assert!(!cidr_match("10.16.0.1", "10.0.0.0/12"));
    // /25 splits the last octet.
    assert!(cidr_match("192.168.1.100", "192.168.1.0/25"));
    assert!(!cidr_match("192.168.1.200", "192.168.1.0/25"));

    // A v4 address must NOT match a v6 prefix or the reverse. Comparing
    // across families is how an allowlist silently stops covering half the
    // traffic.
    assert!(!cidr_match("10.0.0.1", "::/0"));
    assert!(!cidr_match("::1", "0.0.0.0/0"));
    // v6 still works on its own terms.
    assert!(cidr_match("2001:db8::1", "2001:db8::/32"));
    assert!(!cidr_match("2001:db9::1", "2001:db8::/32"));

    // /0 matches everything in its own family, and a prefix wider than the
    // address is refused rather than wrapping.
    assert!(cidr_match("8.8.8.8", "0.0.0.0/0"));
    assert!(!cidr_match("8.8.8.8", "0.0.0.0/33"));
    // A bare address is an exact match, not a silent /0.
    assert!(cidr_match("8.8.8.8", "8.8.8.8"));
    assert!(!cidr_match("8.8.4.4", "8.8.8.8"));
    // Garbage never matches.
    assert!(!cidr_match("not-an-ip", "0.0.0.0/0"));
    assert!(!cidr_match("8.8.8.8", "nonsense"));
}
