//! tool-registry 1, 2, 3, 5; event-subscriptions 1, 2, 3, 6;
//! health-and-metrics 1, 2, 4, 5.

use serde_json::json;
use std::time::Duration;
use symbiotd::health::{CaptureState, Health, CPU_BUDGET_PCT};
use symbiotd::registry::{
    check_supported_schema, validate_args, validate_descriptor, ToolRegistry,
};
use symbiotd::subs::{Filter, SubscriptionSet, BUFFER_MAX, MAX_PER_CLIENT};

fn descriptor(name: &str, effect: &str, category: &str) -> serde_json::Value {
    json!({
        "name": name, "title": "T", "description": "d", "technical": "t",
        "input_schema": {"type": "object", "additionalProperties": false,
                         "properties": {"path": {"type": "string", "minLength": 1}},
                         "required": ["path"]},
        "output_schema": {"type": "object", "additionalProperties": false,
                          "properties": {"ok": {"type": "boolean"}}},
        "effect": effect, "category": category, "reversible": false,
        "idempotent": true, "timeout_ms": 30000,
        "actors": ["human", "copilot"], "remote": true, "dry_run": false,
        "since": "0.1.0"
    })
}

// ----------------------------------------------------------------- registry
#[test]
fn the_real_fixture_descriptors_all_validate() {
    // The ones mock-agent and the App actually use. If these stop validating,
    // the two sides of the contract have drifted.
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/fixtures/tools");
    let mut found = 0;
    for e in std::fs::read_dir(dir).expect("fixtures/tools") {
        let p = e.expect("entry").path();
        if p.extension().and_then(|s| s.to_str()) != Some("json") {
            continue;
        }
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&p).expect("read")).expect("json");
        validate_descriptor(&v).unwrap_or_else(|e| panic!("{p:?}: {e}"));
        found += 1;
    }
    assert_eq!(found, 4, "expected the four increment 0 descriptors");
}

#[test]
fn an_invalid_descriptor_disables_only_that_tool() {
    // Behaviour 3.
    let mut bad = descriptor("bad.tool", "write", "capture_change");
    bad["category"] = json!("observe");   // not in action-schema.md §3
    let mut missing = descriptor("missing.tool", "read", "read");
    missing.as_object_mut().unwrap().remove("since");

    let reg = ToolRegistry::new(vec![
        descriptor("good.one", "read", "read"), bad, missing,
    ]);
    assert_eq!(reg.len(), 1, "only the good tool is served");
    assert!(reg.get("good.one").is_some());
    assert_eq!(reg.disabled().len(), 2);
    let reasons: Vec<&str> = reg.disabled().iter().map(|d| d.reason.as_str()).collect();
    assert!(reasons.iter().any(|r| r.contains("action-schema.md §3")), "{reasons:?}");
    assert!(reasons.iter().any(|r| r.contains("\"since\"")), "{reasons:?}");
}

#[test]
fn a_reversible_write_must_name_an_undo_tool() {
    let mut d = descriptor("x.pause", "write", "capture_change");
    d["reversible"] = json!(true);
    assert!(validate_descriptor(&d).unwrap_err().contains("undo_tool"));
    d["undo_tool"] = json!("x.resume");
    assert!(validate_descriptor(&d).is_ok());
}

#[test]
fn the_list_is_filtered_by_actor_and_remote_and_sorted_by_name() {
    // Behaviours 1 and 5.
    let mut local_only = descriptor("zz.local", "read", "read");
    local_only["remote"] = json!(false);
    let mut operator_only = descriptor("aa.op", "read", "read");
    operator_only["actors"] = json!(["operator"]);

    let reg = ToolRegistry::new(vec![
        descriptor("mm.mid", "read", "read"), local_only, operator_only,
    ]);
    let names = |v: Vec<serde_json::Value>| -> Vec<String> {
        v.iter().map(|d| d["name"].as_str().unwrap().to_string()).collect()
    };
    // Sorted by name regardless of insertion order.
    assert_eq!(names(reg.list(None, false)), vec!["aa.op", "mm.mid", "zz.local"]);
    // A remote connection cannot see the local-only tool.
    assert_eq!(names(reg.list(None, true)), vec!["aa.op", "mm.mid"]);
    // An actor sees only tools that list it.
    assert_eq!(names(reg.list(Some("human"), false)), vec!["mm.mid", "zz.local"]);
    assert_eq!(names(reg.list(Some("operator"), false)), vec!["aa.op"]);
}

#[test]
fn args_are_validated_and_the_first_error_names_its_json_pointer() {
    // Behaviour 2.
    let d = descriptor("x.y", "read", "read");
    let schema = &d["input_schema"];

    assert!(validate_args(schema, &json!({"path": "/tmp"}), "").is_ok());

    let e = validate_args(schema, &json!({}), "").unwrap_err();
    assert!(e.contains("/path") && e.contains("required"), "{e}");

    let e = validate_args(schema, &json!({"path": 7}), "").unwrap_err();
    assert!(e.contains("/path") && e.contains("type string"), "{e}");

    let e = validate_args(schema, &json!({"path": ""}), "").unwrap_err();
    assert!(e.contains("/path") && e.contains("shorter"), "{e}");

    let e = validate_args(schema, &json!({"path": "/x", "extra": 1}), "").unwrap_err();
    assert!(e.contains("/extra") && e.contains("not an allowed property"), "{e}");
}

#[test]
fn an_unsupported_schema_keyword_is_refused_rather_than_ignored() {
    // This is the important one. A validator that skips a keyword it does not
    // understand reports "ok" for args it never checked, which is worse than
    // not validating at all because it looks like it did.
    let bad = json!({"type": "object", "patternProperties": {"^a": {}}});
    let e = check_supported_schema(&bad).unwrap_err();
    assert!(e.contains("patternProperties"), "{e}");
    assert!(e.contains("rather than leaving args unchecked"), "{e}");

    // And a descriptor carrying one is refused at startup.
    let mut d = descriptor("x.y", "read", "read");
    d["input_schema"] = bad;
    assert!(validate_descriptor(&d).unwrap_err().contains("patternProperties"));
}

// ------------------------------------------------------------ subscriptions
fn ev(cat: &str, seq: u64) -> serde_json::Value {
    json!({"event": {"category": cat, "type": "start", "sequence": seq}})
}

#[test]
fn a_filter_is_compiled_once_and_an_unsupported_one_is_refused() {
    // Behaviour 1, and the refusal matters: a filter that quietly matches more
    // than it was asked to is a privacy problem, not a bug.
    assert_eq!(Filter::compile(&serde_json::Value::Null).unwrap(), Filter::All);
    assert_eq!(Filter::compile(&json!({})).unwrap(), Filter::All);
    assert_eq!(
        Filter::compile(&json!({"category": "process"})).unwrap(),
        Filter::Categories(vec!["process".into()])
    );
    let e = Filter::compile(&json!({"where": {"gt": 1}})).unwrap_err();
    assert!(e.contains("unsupported"), "{e}");
    assert!(Filter::compile(&json!({"category": []})).is_err(), "empty matches nothing");
}

#[test]
fn only_matching_events_are_buffered() {
    let mut set = SubscriptionSet::default();
    let id = set.add(Filter::compile(&json!({"category": "process"})).unwrap()).unwrap();
    assert_eq!(set.offer(&ev("process", 1)), 1);
    assert_eq!(set.offer(&ev("network", 2)), 0);
    assert_eq!(set.get(&id).unwrap().len(), 1);
}

#[test]
fn a_batch_is_at_most_200_items() {
    // Behaviour 1.
    let mut set = SubscriptionSet::default();
    set.add(Filter::All).unwrap();
    for i in 0..500 {
        set.offer(&ev("process", i));
    }
    let batches = set.batches();
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].1.len(), 200, "capped at 200");
    // The rest stay buffered for the next push.
    assert_eq!(set.batches()[0].1.len(), 200);
    assert_eq!(set.batches()[0].1.len(), 100);
}

#[test]
fn overflow_drops_the_oldest_and_reports_the_count_once() {
    // Behaviour 2.
    let mut set = SubscriptionSet::default();
    let id = set.add(Filter::All).unwrap();
    for i in 0..(BUFFER_MAX as u64 + 7) {
        set.offer(&ev("process", i));
    }
    assert_eq!(set.get(&id).unwrap().len(), BUFFER_MAX);
    assert_eq!(set.get(&id).unwrap().pending_dropped(), 7);

    let (items, dropped) = {
        let b = set.batches();
        (b[0].1.clone(), b[0].2)
    };
    assert_eq!(dropped, 7, "the push carries the dropped count");
    // The oldest went, so the first surviving item is sequence 7.
    assert_eq!(items[0]["event"]["sequence"], 7);
    // And it is reported once, not on every subsequent push.
    assert_eq!(set.batches()[0].2, 0);
}

#[test]
fn a_client_may_hold_at_most_16_subscriptions() {
    // Behaviour 3.
    let mut set = SubscriptionSet::default();
    for _ in 0..MAX_PER_CLIENT {
        set.add(Filter::All).expect("within the limit");
    }
    let e = set.add(Filter::All).unwrap_err();
    assert!(e.contains("at most 16"), "{e}");
    assert_eq!(set.len(), MAX_PER_CLIENT);
}

#[test]
fn unsubscribe_and_disconnect_free_the_buffers() {
    // Behaviour 6.
    let mut set = SubscriptionSet::default();
    let a = set.add(Filter::All).unwrap();
    let b = set.add(Filter::All).unwrap();
    for i in 0..100 {
        set.offer(&ev("process", i));
    }
    assert!(set.remove(&a));
    assert!(!set.remove(&a), "removing twice is not a success");
    assert_eq!(set.len(), 1);
    assert_eq!(set.get(&b).unwrap().len(), 100);
    set.clear();
    assert!(set.is_empty());
}

// ------------------------------------------------------------------- health
#[test]
fn status_carries_everything_behaviour_1_lists() {
    let h = Health::new("0.1.0");
    h.set_queue_depth(42);
    h.set_modules(vec![json!({"id": "capture.process", "enabled": true, "health": "ok"})]);
    h.record_latency("net", 3000);
    h.record_latency("proc", 900);
    h.record_event();
    h.record_drops(5);

    let s = h.status();
    assert_eq!(s["capture"], "capturing");
    assert_eq!(s["queue_depth"], 42);
    assert_eq!(s["drops_last_5m"], 5);
    assert_eq!(s["latency"]["p50_us"]["net"], 3000);
    assert_eq!(s["latency"]["net_ms"], 3);
    assert!(s["events_per_sec"].as_f64().unwrap() > 0.0);
    assert_eq!(s["modules"][0]["id"], "capture.process");
    assert_eq!(s["version"], "0.1.0");
    for k in ["cpu_pct", "rss_mb", "kill_switch", "active_profile"] {
        assert!(s.get(k).is_some(), "status is missing {k}");
    }
}

#[test]
fn pause_and_resume_flip_the_state_without_tearing_anything_down() {
    // Behaviour 2: the probes stay attached, which is why this is a flag.
    let h = Health::new("0.1.0");
    assert_eq!(h.state(), CaptureState::Capturing);
    h.set_paused(true);
    assert_eq!(h.state(), CaptureState::Paused);
    assert_eq!(h.status()["capture"], "paused");
    h.set_paused(false);
    assert_eq!(h.state(), CaptureState::Capturing);
}

#[test]
fn cpu_and_rss_are_sampled_from_proc_self() {
    // Behaviour 4. CPU is a RATE, so the first sample establishes a baseline
    // and reports 0 rather than a number computed against process start.
    let h = Health::new("0.1.0");
    h.sample_proc();
    assert_eq!(h.status()["cpu_pct"], 0.0, "one sample cannot give a rate");
    assert!(h.status()["rss_mb"].as_f64().unwrap() > 0.0, "RSS is immediate");

    // Burn a little CPU, then sample again.
    let t = std::time::Instant::now();
    let mut x: u64 = 0;
    while t.elapsed() < Duration::from_millis(120) {
        x = x.wrapping_mul(31).wrapping_add(7);
    }
    std::hint::black_box(x);
    h.sample_proc();
    let pct = h.status()["cpu_pct"].as_f64().unwrap();
    assert!(pct > 0.0, "a second sample must give a rate, got {pct}");
}

#[test]
fn over_budget_event() {
    // Behaviour 5: "exceeds 10% of one core for 60 s". The old version of this
    // test only checked that the event does NOT fire before the window — it
    // never showed it firing, so an implementation that never fired would have
    // passed it.
    let h = Health::new("0.1.0");
    assert!(CPU_BUDGET_PCT > 0.0);

    // Two samples with real CPU burned in between, so cpu_pct is genuinely
    // over 10% of a core rather than forced by a test hook.
    h.sample_proc();
    let t = std::time::Instant::now();
    let mut x: u64 = 0;
    while t.elapsed() < Duration::from_millis(120) {
        x = x.wrapping_mul(31).wrapping_add(7);
    }
    std::hint::black_box(x);
    h.sample_proc();
    let pct = h.status()["cpu_pct"].as_f64().expect("cpu_pct");
    assert!(pct > CPU_BUDGET_PCT, "the burn must put us over budget, got {pct}");

    let now = std::time::Instant::now();
    assert!(h.over_budget_event(now).is_none(),
            "a single over-budget sample must not fire the event");
    assert!(h.over_budget_event(now + Duration::from_secs(59)).is_none(),
            "59 s is not the window");

    let e = h.over_budget_event(now + Duration::from_secs(61))
        .expect("the event is due once the whole window has passed");
    assert_eq!(e["event"]["category"], "agent");
    assert_eq!(e["event"]["type"], "error");
    assert_eq!(e["symbiot"]["tags"][0], "over_budget");
    assert_eq!(e["error"]["window_s"], 60);
    assert!(e["error"]["cpu_pct"].as_f64().expect("cpu_pct") > CPU_BUDGET_PCT);

    // Armed again only after recovery: the same window must not fire twice, or
    // a busy minute would produce an event per tick.
    assert!(h.over_budget_event(now + Duration::from_secs(120)).is_none(),
            "the event must not re-fire without a new over-budget window");

    // Arm a SECOND window with another burn, so the next assertion is about
    // idle sampling clearing it rather than about the first window's clear.
    let t = std::time::Instant::now();
    let mut x: u64 = 0;
    while t.elapsed() < Duration::from_millis(120) {
        x = x.wrapping_mul(31).wrapping_add(7);
    }
    std::hint::black_box(x);
    h.sample_proc();
    assert!(h.over_budget_event(now + Duration::from_secs(300)).is_some(),
            "the second burn must arm a fresh window");

    // Now arm a third and let an IDLE sample clear it: dropping back under
    // budget has to disarm, or one brief spike would keep the Agent
    // permanently one tick away from an over_budget event.
    let t = std::time::Instant::now();
    let mut x: u64 = 0;
    while t.elapsed() < Duration::from_millis(120) {
        x = x.wrapping_mul(31).wrapping_add(7);
    }
    std::hint::black_box(x);
    h.sample_proc();
    std::thread::sleep(Duration::from_millis(200));
    h.sample_proc();
    assert!(h.status()["cpu_pct"].as_f64().expect("cpu_pct") < CPU_BUDGET_PCT,
            "the idle sample should be under budget");
    assert!(h.over_budget_event(now + Duration::from_secs(600)).is_none(),
            "an idle sample must disarm the window");
}

// ---------------------------------------------------------------- the socket

/// Behaviour 1 of local-socket-server: `0660 root:symbiot`.
///
/// The regression these guard: `bind` set the mode to 0660 and never called
/// chown, while a comment claimed chown "needs root". The socket was therefore
/// `root:root` on a real install and every non-root member of the `symbiot`
/// group was refused — the precise failure D-071 exists to prevent. `ls -l`
/// shows `srw-rw----`, which looks correct, so nothing caught it until the
/// package could be installed on a guest at all.
#[test]
fn bind_sets_the_mode_and_reports_whether_it_set_the_group() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("symbiotd-sock-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    let path = dir.join("agent.sock");

    let (_l, warning) = symbiotd::toolapi::bind(&path).expect("bind");
    let mode = std::fs::metadata(&path).expect("stat").permissions().mode() & 0o777;
    assert_eq!(mode, 0o660, "the socket must be 0660");

    // These tests run unprivileged, so group ownership cannot be set — and the
    // function must SAY so rather than return success. The message is what an
    // operator reads, so it has to name the actual obstacle.
    let why = warning.expect(
        "unprivileged bind cannot chown, so it must report a reason; \
         returning no reason is how the original bug hid",
    );
    assert!(!why.is_empty());
    assert!(
        why.contains("symbiot") || why.contains("not root"),
        "the reason must name the group or the privilege: {why}"
    );

    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&dir);
}

#[test]
fn bind_replaces_a_stale_socket_file() {
    let dir = std::env::temp_dir().join(format!("symbiotd-stale-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp dir");
    let path = dir.join("agent.sock");
    // A previous unclean stop leaves the file behind; bind must not fail with
    // EADDRINUSE, or a crash would require manual cleanup before restart.
    std::fs::write(&path, b"stale").expect("write stale file");
    let (_l, _w) = symbiotd::toolapi::bind(&path).expect("bind over a stale file");
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&dir);
}
