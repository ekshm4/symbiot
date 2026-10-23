//! config-system behaviours 1 and 3; normalization behaviours 1, 2, 3 and 5.

use serde_json::json;
use std::path::Path;
use symbiotd::config;
use symbiotd::normalize::{allowed_types, Normalizer, Reject, MAX_EVENT_BYTES};

// ------------------------------------------------------------------ config
#[test]
fn a_missing_file_means_all_defaults_and_is_not_an_error() {
    // Behaviour 1.
    let cfg = config::load(Some(Path::new("/nonexistent/symbiotd.toml"))).expect("not an error");
    assert_eq!(cfg, config::Config::default());
    assert!(cfg.source.is_none(), "defaults have no source file");
    assert_eq!(cfg.capture.queue_capacity, 50_000);
    assert_eq!(cfg.api.max_clients, 20);
}

#[test]
fn values_from_the_file_override_defaults() {
    let text = r#"
[capture]
queue_capacity = 1234
rate_limit_eps = 99

[storage]
path = "/tmp/x.db"
events_max_gb = 2

[api]
socket = "/tmp/s.sock"
max_clients = 5
"#;
    let cfg = config::parse(text, Path::new("test.toml")).expect("parses");
    assert_eq!(cfg.capture.queue_capacity, 1234);
    assert_eq!(cfg.capture.rate_limit_eps, 99);
    assert_eq!(cfg.capture.burst, 50_000, "unset keys keep their default");
    assert_eq!(cfg.storage.path, Path::new("/tmp/x.db"));
    assert_eq!(cfg.storage.events_max_days, 30);
    assert_eq!(cfg.api.max_clients, 5);
    assert!(cfg.warnings.is_empty());
}

#[test]
fn unknown_top_level_keys_warn_once_each_and_are_ignored() {
    // Behaviour 3. Refusing to start on an unknown key would make a downgrade
    // unrecoverable, so they are warnings.
    let text = r#"
[capture]
queue_capacity = 7

[future_feature]
enabled = true

[another_unknown]
x = 1
"#;
    let cfg = config::parse(text, Path::new("test.toml")).expect("parses");
    assert_eq!(cfg.capture.queue_capacity, 7, "known keys still apply");
    assert_eq!(cfg.warnings.len(), 2, "one warning each: {:?}", cfg.warnings);
    assert!(cfg.warnings.iter().any(|w| w.contains("future_feature")));
    assert!(cfg.warnings.iter().any(|w| w.contains("another_unknown")));
}

#[test]
fn a_modules_table_is_accepted_without_a_warning() {
    // Per-module validation is behaviour 2 and not in increment 0, but warning
    // about `modules` would be wrong — it is a known table.
    let cfg = config::parse("[modules.file_watch]\npaths = []\n", Path::new("t.toml"))
        .expect("parses");
    assert!(cfg.warnings.is_empty(), "{:?}", cfg.warnings);
}

#[test]
fn a_malformed_file_is_an_error_rather_than_a_silent_fallback() {
    // Falling back to defaults because a file could not be parsed would start
    // the Agent in a configuration nobody chose.
    let err = config::parse("[capture\nbroken", Path::new("t.toml"))
        .expect_err("must not fall back");
    assert!(format!("{err}").contains("not valid TOML"), "{err}");
}

// --------------------------------------------------------------- normalize
fn norm() -> Normalizer {
    Normalizer::new("agent-1", "0.1.0", "test-host", 0)
}

fn producer_event() -> serde_json::Value {
    json!({
        "@timestamp": "2026-10-05T08:00:00.000000Z",
        "event": {"kind": "event", "category": "process", "type": "start",
                  "action": "exec", "module": "capture.process"},
        "process": {"pid": 42, "name": "git"}
    })
}

#[test]
fn the_normalizer_assigns_the_envelope() {
    // Behaviour 2.
    let n = norm();
    let out = n.normalize(producer_event(), "2026-10-05T08:00:00.100000Z").expect("ok");
    assert_eq!(out["event"]["sequence"], 1);
    assert_eq!(out["event"]["ingested"], "2026-10-05T08:00:00.100000Z");
    assert_eq!(out["schema"]["version"], "1.0");
    assert_eq!(out["agent"]["id"], "agent-1");
    assert_eq!(out["agent"]["version"], "0.1.0");
    assert_eq!(out["host"]["hostname"], "test-host");
    assert!(out["symbiot"]["redactions"].is_array());
    let id = out["event"]["id"].as_str().expect("an id");
    assert_eq!(id.len(), 26, "a ULID is 26 characters: {id}");
    assert!(id.chars().all(|c| "0123456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c)), "{id}");
}

#[test]
fn sequence_is_monotonic_and_can_resume_after_a_restart() {
    let n = norm();
    for want in 1..=5 {
        let out = n.normalize(producer_event(), "t").expect("ok");
        assert_eq!(out["event"]["sequence"], want);
    }
    // Behaviour 2 says the sequence is persisted across restarts, so a new
    // normalizer seeded from the store continues rather than restarting at 1.
    let resumed = Normalizer::new("agent-1", "0.1.0", "test-host", 5);
    let out = resumed.normalize(producer_event(), "t").expect("ok");
    assert_eq!(out["event"]["sequence"], 6);
}

#[test]
fn events_missing_required_fields_are_rejected_and_counted_per_module() {
    // Behaviour 1.
    let n = norm();
    for field in ["@timestamp", "event.kind", "event.category", "event.type",
                  "event.action", "event.module"] {
        let mut e = producer_event();
        // Remove just that one field.
        if let Some((a, b)) = field.split_once('.') {
            e[a].as_object_mut().unwrap().remove(b);
        } else {
            e.as_object_mut().unwrap().remove(field);
        }
        let err = n.normalize(e, "t").expect_err("must reject");
        assert!(matches!(err, Reject::MissingField { .. }), "{field}: {err:?}");
    }
    let (total, by_module) = n.rejects();
    assert_eq!(total, 6);
    // The one missing event.module is counted as "unknown"; the rest name it.
    assert_eq!(by_module.get("capture.process").copied().unwrap_or(0), 5);
    assert_eq!(by_module.get("unknown").copied().unwrap_or(0), 1);
}

#[test]
fn a_rejected_event_does_not_burn_a_sequence_number() {
    // Otherwise the sequence would have holes that look like lost events, and
    // behaviour 6 of agent-client backfills by sequence.
    let n = norm();
    let mut bad = producer_event();
    bad.as_object_mut().unwrap().remove("@timestamp");
    assert!(n.normalize(bad, "t").is_err());
    let good = n.normalize(producer_event(), "t").expect("ok");
    assert_eq!(good["event"]["sequence"], 1, "the first GOOD event is sequence 1");
}

#[test]
fn an_unknown_category_or_type_pair_is_rejected_not_coerced() {
    // Behaviour 3. Coercing would store an event under a category nothing queries.
    let n = norm();
    let mut e = producer_event();
    e["event"]["category"] = json!("telepathy");
    assert!(matches!(n.normalize(e, "t").expect_err("reject"),
                     Reject::UnknownCategory { .. }));

    let mut e = producer_event();
    e["event"]["type"] = json!("levitate");
    match n.normalize(e, "t").expect_err("reject") {
        Reject::UnknownType { category, etype } => {
            assert_eq!(category, "process");
            assert_eq!(etype, "levitate");
        }
        other => panic!("wrong rejection: {other:?}"),
    }
}

#[test]
fn the_category_type_table_matches_the_event_schema() {
    // Spot-checks against event-schema.md §2, including the pairs that are
    // easy to get wrong.
    assert!(allowed_types("network").unwrap().contains(&"connection"));
    assert!(!allowed_types("network").unwrap().contains(&"change"));
    assert!(allowed_types("agent").unwrap().contains(&"error"));
    assert!(allowed_types("cloud").unwrap().contains(&"info"));
    assert!(allowed_types("iam").unwrap().contains(&"admin"));
    assert!(allowed_types("nonsense").is_none());
}

#[test]
fn oversized_events_are_truncated_longest_field_first_and_tagged() {
    // Behaviour 5.
    let n = norm();
    let mut e = producer_event();
    e["process"]["command_line"] = json!("x".repeat(90_000));
    e["process"]["cwd"] = json!("/a/short/path");
    let out = n.normalize(e, "t").expect("ok");

    let size = serde_json::to_vec(&out).unwrap().len();
    assert!(size <= MAX_EVENT_BYTES, "still {size} bytes");
    let cl = out["process"]["command_line"].as_str().unwrap();
    assert!(cl.ends_with("…[truncated]"), "longest field should be cut");
    assert_eq!(out["process"]["cwd"], "/a/short/path", "short fields untouched");
    assert!(out["symbiot"]["tags"].as_array().unwrap().iter().any(|t| t == "truncated"));
    // The envelope must survive truncation intact.
    assert_eq!(out["event"]["category"], "process");
    assert_eq!(out["agent"]["id"], "agent-1");
}

#[test]
fn an_event_already_under_the_limit_is_untouched() {
    let n = norm();
    let out = n.normalize(producer_event(), "t").expect("ok");
    assert!(out["symbiot"].get("tags").is_none()
            || !out["symbiot"]["tags"].as_array().unwrap().iter().any(|t| t == "truncated"));
}

#[test]
fn event_id_is_a_real_ulid_whose_timestamp_decodes_to_now() {
    // normalization behaviour 2 says event.id is a ULID. Checking only that it
    // is 26 Crockford characters passes for any 26 characters -- an earlier
    // version derived the timestamp half from the sequence number, so it
    // decoded to 1970 and two Agents' ids would not interleave in time order.
    const A32: &str = "0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    fn decode_ms(id: &str) -> u64 {
        id.chars().take(10).fold(0u64, |acc, c| {
            acc * 32 + A32.find(c).expect("crockford base32") as u64
        })
    }
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;

    let n = norm();
    let out = n.normalize(producer_event(), "t").expect("ok");
    let id = out["event"]["id"].as_str().expect("an id");
    assert_eq!(id.len(), 26);
    let ms = decode_ms(id);
    let skew = ms.abs_diff(now_ms);
    assert!(skew < 5_000, "the ULID timestamp decodes to {ms}, {skew} ms from now");

    // Ids must sort in the same order as time, which is the property a ULID is
    // chosen for.
    let mut ids: Vec<String> = Vec::new();
    for _ in 0..50 {
        let e = n.normalize(producer_event(), "t").expect("ok");
        ids.push(e["event"]["id"].as_str().unwrap().to_string());
    }
    let mut sorted = ids.clone();
    sorted.sort();
    assert_eq!(ids, sorted, "ULIDs must be lexicographically time-ordered");

    // And they must be unique, because event.id is the store's primary key.
    let unique: std::collections::BTreeSet<&String> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate event.id within one millisecond");
}

// ------------------------------------------- redaction behaviour 5, via config

/// The gap this closes: `Rules::compile` was a validator nobody called.
/// `capture.redaction.custom_patterns` was accepted by the config parser and
/// never reached the redactor, so an operator's own patterns silently never
/// fired — a privacy hole they believed was closed.
#[test]
fn custom_redaction_patterns_are_loaded_from_config_and_bad_ones_are_named() {
    let dir = std::env::temp_dir().join(format!("symbiotd-cfg-cr-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let path = dir.join("symbiotd.toml");
    std::fs::write(
        &path,
        r#"
[capture]
rate_limit_eps = 1000

[[capture.redaction.custom_patterns]]
name = "staff-id"
regex = "EMP-[0-9]{6}"
reason = "an internal staff identifier"

[[capture.redaction.custom_patterns]]
name = "broken"
regex = "EMP-([0-9]{6}"
reason = "unbalanced parenthesis"
"#,
    )
    .expect("write");

    let cfg = symbiotd::config::load(Some(&path)).expect("load");

    // The good one is loaded...
    assert_eq!(cfg.capture.custom_redaction.len(), 1, "{:?}", cfg.capture.custom_redaction);
    assert_eq!(cfg.capture.custom_redaction[0].name, "staff-id");
    assert_eq!(cfg.capture.custom_redaction[0].regex, "EMP-[0-9]{6}");

    // ...and the broken one is REPORTED BY NAME rather than dropped. A rule
    // that failed to load and said nothing is the whole problem.
    assert_eq!(cfg.capture.custom_redaction_errors.len(), 1);
    assert_eq!(cfg.capture.custom_redaction_errors[0].0, "broken");
    assert!(
        !cfg.capture.custom_redaction_errors[0].1.is_empty(),
        "the reason must say why it was refused"
    );

    // One bad pattern must not take the good one down with it.
    assert!(cfg.capture.custom_redaction.iter().any(|r| r.name == "staff-id"));

    // And the loaded rule really does compile and match, so "loaded" means
    // usable rather than merely stored.
    let rules = symbiotd::redact::Rules::compile(&cfg.capture.custom_redaction).expect("compile");
    let (clean, found) = rules.redact_str("field", "ticket for EMP-123456 please");
    assert!(!clean.contains("EMP-123456"), "{clean}");
    assert_eq!(found.len(), 1, "{found:?}");

    // A config with no custom patterns yields none — the parser must not
    // invent a default rule set.
    std::fs::write(&path, "[capture]\nburst = 10\n").expect("write");
    let bare = symbiotd::config::load(Some(&path)).expect("load");
    assert!(bare.capture.custom_redaction.is_empty());
    assert!(bare.capture.custom_redaction_errors.is_empty());

    let _ = std::fs::remove_dir_all(&dir);
}
