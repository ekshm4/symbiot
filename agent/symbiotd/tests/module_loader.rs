//! `03-agent/01-runtime/module-loader` — the nine increment-2 tests.
//!
//! Almost every behaviour is isolation: one module failing, panicking or
//! flooding must not take anything else with it, because a security agent
//! that stops working when a part of it breaks is a security agent that is
//! off exactly when it is needed.

use serde_json::{json, Value};
use std::collections::HashMap;
use symbiotd::modules::*;

fn spec(id: &str, tools: &[&str], subs: &[&str]) -> ModuleSpec {
    ModuleSpec {
        id: id.into(),
        name: format!("The {id} module"),
        version: "1.0".into(),
        tools: tools.iter().map(|s| s.to_string()).collect(),
        subscribes: subs.iter().map(|s| s.to_string()).collect(),
        enabled_by_default: true,
    }
}

fn three() -> Vec<ModuleSpec> {
    vec![
        spec("compliance", &["compliance.scan"], &["file/*"]),
        spec("cloud", &["cloud.list_sources"], &["network/connection"]),
        spec("usb_guard", &["usb_guard.list_devices"], &["device/*"]),
    ]
}

fn ev(category: &str, etype: &str) -> Value {
    json!({"event": {"category": category, "type": etype, "kind": "event"}})
}

fn all_ok(_s: &ModuleSpec) -> StartOutcome {
    StartOutcome::Ok
}

/// 1. A module whose init or start fails is marked Failed with its error, and
///    the Agent carries on.
#[test]
fn failed_module_isolated() {
    let mut reg = ModuleRegistry::default();
    let mut start = |s: &ModuleSpec| {
        if s.id == "cloud" {
            StartOutcome::Failed("no credentials configured".into())
        } else {
            StartOutcome::Ok
        }
    };
    let errors = reg.load(three(), &|_| None, &mut start);

    assert_eq!(reg.get("cloud").expect("cloud").health, Health::Failed);
    assert_eq!(
        reg.get("cloud").expect("cloud").error.as_deref(),
        Some("no credentials configured"),
        "the reason is kept: 'failed' with no reason is a support question nobody can answer"
    );

    // The others are untouched — this is the whole claim.
    assert!(reg.get("compliance").expect("c").health.is_running());
    assert!(reg.get("usb_guard").expect("u").health.is_running());
    // Including the one AFTER the failure in registry order, which is the one
    // a loader that aborted would have skipped.
    assert_eq!(reg.ids(), vec!["compliance", "cloud", "usb_guard"]);

    // An agent/error is emitted for it, and only for it.
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0]["event"]["category"], "agent");
    assert_eq!(errors[0]["event"]["type"], "error");
    assert_eq!(errors[0]["error"]["module"], "cloud");
    assert!(errors[0]["error"]["message"].as_str().expect("msg").contains("credentials"));

    // A failed module holds no tasks.
    assert_eq!(reg.get("cloud").expect("cloud").tasks, 0);
    assert_eq!(reg.get("compliance").expect("c").tasks, 1);
}

/// 2. A panic is caught: the module is Failed, its tasks cancelled, and an
///    `agent/error` emitted.
#[test]
fn panic_isolated() {
    let mut reg = ModuleRegistry::default();
    let mut start = |s: &ModuleSpec| {
        if s.id == "compliance" {
            StartOutcome::Panicked("index out of bounds".into())
        } else {
            StartOutcome::Ok
        }
    };
    let errors = reg.load(three(), &|_| None, &mut start);

    let m = reg.get("compliance").expect("compliance");
    assert_eq!(m.health, Health::Failed);
    assert_eq!(m.tasks, 0, "its tasks are cancelled");
    // A panic is distinguishable from an ordinary failure, because the fix is
    // different: one is a config problem, the other is a bug.
    let why = m.error.clone().expect("a reason");
    assert!(why.contains("panicked"), "{why}");
    assert!(why.contains("index out of bounds"), "{why}");

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["symbiot"]["tags"][0], "module_failed");

    // The panic happened in the FIRST module and the other two still ran.
    assert!(reg.get("cloud").expect("c").health.is_running());
    assert!(reg.get("usb_guard").expect("u").health.is_running());
}

/// 3. A module disabled in config is never initialized and holds nothing.
#[test]
fn disabled_module_zero_cost() {
    let mut reg = ModuleRegistry::default();
    let started: std::cell::RefCell<Vec<String>> = std::cell::RefCell::new(Vec::new());
    let mut start = |s: &ModuleSpec| {
        started.borrow_mut().push(s.id.clone());
        StartOutcome::Ok
    };
    let cfg: HashMap<&str, bool> = [("cloud", false)].into_iter().collect();
    reg.load(three(), &|id| cfg.get(id).copied(), &mut start);

    // `start` was never called for it. That is the test: "zero cost" is not
    // observable from the outside otherwise.
    assert_eq!(started.borrow().as_slice(), ["compliance", "usb_guard"],
               "a disabled module must not be initialized at all");

    let m = reg.get("cloud").expect("cloud");
    assert_eq!(m.health, Health::Disabled);
    assert_eq!(m.tasks, 0);
    assert_eq!(m.queue_len(), 0);
    assert!(m.error.is_none(), "disabled is not an error");

    // It is still REGISTERED, so `system.modules` can show it as off rather
    // than omitting it — a module a user cannot see is one they cannot
    // switch on.
    assert!(reg.ids().contains(&"cloud"));
    assert_eq!(reg.len(), 3);

    // Its tools are not served.
    assert_eq!(reg.resolve("cloud.list_sources").expect_err("disabled").code(),
               "MODULE_DISABLED");

    // And it receives no events.
    let mut reg2 = reg;
    let took = reg2.deliver(&ev("network", "connection"));
    assert!(!took.contains(&"cloud".to_string()), "{took:?}");

    // `enabled_by_default: false` has the same effect with no config at all.
    let mut off = spec("optional", &[], &[]);
    off.enabled_by_default = false;
    let mut reg3 = ModuleRegistry::default();
    reg3.load(vec![off], &|_| None, &mut all_ok);
    assert_eq!(reg3.get("optional").expect("o").health, Health::Disabled);

    // And config OVERRIDES the default, in both directions.
    let mut off2 = spec("optional", &[], &[]);
    off2.enabled_by_default = false;
    let mut reg4 = ModuleRegistry::default();
    let on: HashMap<&str, bool> = [("optional", true)].into_iter().collect();
    reg4.load(vec![off2], &|id| on.get(id).copied(), &mut all_ok);
    assert!(reg4.get("optional").expect("o").health.is_running());
}

/// 4. `system.set_module_enabled` stops or starts at runtime.
#[test]
fn runtime_enable_disable() {
    let mut reg = ModuleRegistry::default();
    reg.load(three(), &|_| None, &mut all_ok);
    assert!(reg.get("cloud").expect("c").health.is_running());
    assert!(reg.resolve("cloud.list_sources").is_ok());

    // Stop it. No restart of the Agent, and the others are unaffected.
    assert_eq!(reg.set_enabled("cloud", false, &mut all_ok).expect("stopped"),
               Health::Stopped);
    assert_eq!(reg.get("cloud").expect("c").health, Health::Stopped);
    assert_eq!(reg.get("cloud").expect("c").tasks, 0);
    assert!(reg.get("compliance").expect("c").health.is_running());
    assert_eq!(reg.resolve("cloud.list_sources").expect_err("stopped").code(),
               "MODULE_DISABLED");

    // Start it again.
    assert_eq!(reg.set_enabled("cloud", true, &mut all_ok).expect("started"),
               Health::Running);
    assert!(reg.resolve("cloud.list_sources").is_ok());

    // A stopped module's queued events are dropped rather than held, or it
    // would come back to a flood of stale events.
    reg.deliver(&ev("network", "connection"));
    assert_eq!(reg.get("cloud").expect("c").queue_len(), 1);
    reg.set_enabled("cloud", false, &mut all_ok).expect("stopped");
    assert_eq!(reg.get("cloud").expect("c").queue_len(), 0);

    // A start that FAILS leaves it Failed with the reason rather than
    // pretending it came back.
    let mut bad = |_s: &ModuleSpec| StartOutcome::Failed("still broken".into());
    assert_eq!(reg.set_enabled("cloud", true, &mut bad).expect("tried"), Health::Failed);
    assert_eq!(reg.get("cloud").expect("c").error.as_deref(), Some("still broken"));
    assert_eq!(reg.resolve("cloud.list_sources").expect_err("failed").code(),
               "MODULE_FAILED");

    // A module nobody registered cannot be enabled.
    assert_eq!(reg.set_enabled("invented", true, &mut all_ok).expect_err("unknown").code(),
               "NOT_FOUND");

    // A stopped module KEEPS its tool claim. Freeing it would let another
    // module take the name while this one is off, and the restart would then
    // fail with CONFLICT on its own tool. Nothing is served meanwhile
    // because `resolve` answers from the module's health.
    let mut reg2 = ModuleRegistry::default();
    reg2.load(three(), &|_| None, &mut all_ok);
    assert_eq!(reg2.tool_owner("cloud.list_sources"), Some("cloud"));
    reg2.set_enabled("cloud", false, &mut all_ok).expect("stopped");
    assert_eq!(reg2.tool_owner("cloud.list_sources"), Some("cloud"),
               "the claim survives being switched off");
    assert_eq!(reg2.resolve("cloud.list_sources").expect_err("off").code(),
               "MODULE_DISABLED");
    // So the restart works rather than conflicting with itself.
    assert_eq!(reg2.set_enabled("cloud", true, &mut all_ok).expect("restarted"),
               Health::Running);
    assert!(reg2.resolve("cloud.list_sources").is_ok());
}

/// 5. Each event reaches every running module whose filter matches, and one
///    module never blocks another.
#[test]
fn event_routing_nonblocking() {
    let mut reg = ModuleRegistry::default();
    reg.load(three(), &|_| None, &mut all_ok);

    // Filters select. `file/*` takes any file event, `network/connection`
    // only that pair.
    assert_eq!(reg.deliver(&ev("file", "access")), vec!["compliance"]);
    assert_eq!(reg.deliver(&ev("network", "connection")), vec!["cloud"]);
    assert_eq!(reg.deliver(&ev("device", "start")), vec!["usb_guard"]);
    // A near-miss on the type does NOT match.
    assert!(reg.deliver(&ev("network", "end")).is_empty());
    // An event nobody wants reaches nobody, rather than everybody.
    assert!(reg.deliver(&ev("process", "start")).is_empty());

    // The filter syntax, directly.
    assert!(matches("*", "anything", "at-all"));
    assert!(matches("file/*", "file", "access"));
    assert!(matches("*/error", "agent", "error"));
    assert!(!matches("file/*", "network", "access"));
    assert!(!matches("*/error", "agent", "info"));
    assert!(matches("file", "file", "access"), "a bare category means any type");

    // Two modules on the same event both get it.
    let mut reg2 = ModuleRegistry::default();
    reg2.load(vec![spec("a", &[], &["file/*"]), spec("b", &[], &["file/access"])],
              &|_| None, &mut all_ok);
    let took = reg2.deliver(&ev("file", "access"));
    assert_eq!(took, vec!["a", "b"]);

    // The bound: per module, drop-OLDEST, counted. The claim is isolation,
    // so this drains ONE module every tick and lets the other fall behind:
    // the one keeping up must be unaffected by the one that is not.
    let mut reg3 = ModuleRegistry::default();
    reg3.load(vec![spec("slow", &[], &["file/*"]), spec("fast", &[], &["file/*"])],
              &|_| None, &mut all_ok);
    for i in 0..(CHANNEL_CAPACITY + 50) {
        let mut e = ev("file", "access");
        e["seq"] = json!(i);
        reg3.deliver(&e);
        reg3.get_mut("fast").expect("fast").take_events();
    }

    let slow = reg3.get("slow").expect("slow");
    assert_eq!(slow.queue_len(), CHANNEL_CAPACITY, "the bound holds for the slow one");
    assert_eq!(slow.dropped, 50, "and its drops are counted");

    let fast = reg3.get("fast").expect("fast");
    assert_eq!(fast.dropped, 0, "the module keeping up lost nothing");
    assert_eq!(fast.queue_len(), 0);
    assert_eq!(CHANNEL_CAPACITY, 1_024);

    // Drop-OLDEST: the newest event survives. Dropping the newest instead
    // would leave a stuck module permanently blind to the present, which is
    // the worse failure for a security module.
    let mut reg4 = ModuleRegistry::default();
    reg4.load(vec![spec("m", &[], &["file/*"])], &|_| None, &mut all_ok);
    for i in 0..(CHANNEL_CAPACITY + 1) {
        let mut e = ev("file", "access");
        e["seq"] = json!(i);
        reg4.deliver(&e);
    }
    assert_eq!(reg4.get("m").expect("m").dropped, 1);
    let held = reg4.get_mut("m").expect("m").take_events();
    assert_eq!(held.len(), CHANNEL_CAPACITY);
    assert_eq!(held[0]["seq"], 1, "event 0 was dropped, not event 1024");
    assert_eq!(held[held.len() - 1]["seq"], CHANNEL_CAPACITY as u64,
               "the newest is kept");
}

/// 6. `ToolRouter::list` is core plus running modules, filtered; a stopped
///    module's tools are omitted.
#[test]
fn tool_list_filtered() {
    let core = vec![
        json!({"name": "destinations.list", "actors": ["human", "copilot"], "remote": true}),
        json!({"name": "system.modules", "actors": ["human"], "remote": false}),
    ];
    let mut reg = ModuleRegistry::default();
    reg.load(three(), &|_| None, &mut all_ok);

    let names: Vec<String> = reg.list_tools(&core, None, false)
        .iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
    assert!(names.contains(&"destinations.list".to_string()), "{names:?}");
    assert!(names.contains(&"compliance.scan".to_string()), "a module's tool: {names:?}");
    assert!(names.contains(&"cloud.list_sources".to_string()), "{names:?}");
    // Sorted, so two calls agree.
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);

    // A stopped module's tools are OMITTED, not listed as broken: a tool a
    // client can see is a tool it will try.
    reg.set_enabled("cloud", false, &mut all_ok).expect("stopped");
    let names: Vec<String> = reg.list_tools(&core, None, false)
        .iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
    assert!(!names.contains(&"cloud.list_sources".to_string()), "{names:?}");
    assert!(names.contains(&"compliance.scan".to_string()), "the others remain: {names:?}");

    // A failed module's tools are omitted too.
    let mut reg2 = ModuleRegistry::default();
    let mut bad = |s: &ModuleSpec| if s.id == "compliance" {
        StartOutcome::Failed("x".into())
    } else {
        StartOutcome::Ok
    };
    reg2.load(three(), &|_| None, &mut bad);
    let names: Vec<String> = reg2.list_tools(&core, None, false)
        .iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
    assert!(!names.contains(&"compliance.scan".to_string()), "{names:?}");

    // Filtered by actor and by remote, the same way the core registry is.
    let for_copilot: Vec<String> = reg.list_tools(&core, Some("copilot"), false)
        .iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
    assert!(for_copilot.contains(&"destinations.list".to_string()));
    assert!(!for_copilot.contains(&"system.modules".to_string()),
            "system.modules is human-only: {for_copilot:?}");

    let remote: Vec<String> = reg.list_tools(&core, None, true)
        .iter().map(|t| t["name"].as_str().unwrap_or("").to_string()).collect();
    assert_eq!(remote, vec!["destinations.list"], "only remote-enabled tools: {remote:?}");
}

/// 7. Invoking a tool of a disabled or failed module is refused, and the two
///    are different problems.
#[test]
fn tool_invoke_unavailable_module() {
    let mut reg = ModuleRegistry::default();
    let mut bad = |s: &ModuleSpec| if s.id == "cloud" {
        StartOutcome::Failed("no credentials".into())
    } else {
        StartOutcome::Ok
    };
    reg.load(three(), &|_| None, &mut bad);

    // MODULE_FAILED: the user cannot fix this by switching it on.
    let e = reg.resolve("cloud.list_sources").expect_err("failed");
    assert_eq!(e.code(), "MODULE_FAILED");
    assert!(e.to_string().contains("cloud"), "{e}");
    assert!(e.to_string().contains("no credentials"), "it carries the reason: {e}");

    // MODULE_DISABLED: they can. Different code, because the next action
    // differs.
    reg.set_enabled("usb_guard", false, &mut all_ok).expect("stopped");
    let e = reg.resolve("usb_guard.list_devices").expect_err("disabled");
    assert_eq!(e.code(), "MODULE_DISABLED");
    assert!(e.to_string().contains("turn it on"), "{e}");
    assert_ne!(e.code(), "MODULE_FAILED");

    // A tool nobody declares is NOT_FOUND, which is a third thing.
    assert_eq!(reg.resolve("invented.tool").expect_err("unknown").code(), "NOT_FOUND");

    // A running module's tool resolves.
    assert_eq!(reg.resolve("compliance.scan").expect("ok").spec.id, "compliance");
}

/// 8. Two modules declaring the same tool name: the SECOND fails with
///    CONFLICT.
#[test]
fn duplicate_tool_conflict() {
    let mut reg = ModuleRegistry::default();
    let errors = reg.load(
        vec![
            spec("first", &["shared.tool"], &[]),
            spec("second", &["shared.tool", "own.tool"], &[]),
        ],
        &|_| None,
        &mut all_ok,
    );

    // The FIRST keeps the tool; the second fails. Which one wins must be
    // deterministic, or whose tool answers depends on iteration order.
    assert!(reg.get("first").expect("first").health.is_running());
    assert_eq!(reg.get("second").expect("second").health, Health::Failed);
    let why = reg.get("second").expect("second").error.clone().expect("a reason");
    assert!(why.contains("CONFLICT"), "{why}");
    assert!(why.contains("shared.tool"), "it names the tool: {why}");
    assert!(why.contains("first"), "and who already serves it: {why}");

    // The conflicting module's OTHER tools are not served either — a half
    // loaded module is not a module.
    assert_eq!(reg.resolve("own.tool").expect_err("failed").code(), "MODULE_FAILED");
    assert_eq!(reg.resolve("shared.tool").expect("ok").spec.id, "first");

    // And it CLAIMS none of them, so a later module may provide `own.tool`.
    // Claiming names on behalf of a module that failed to load would block a
    // working replacement.
    assert_eq!(reg.tool_owner("shared.tool"), Some("first"));
    assert_eq!(reg.tool_owner("own.tool"), None,
               "a failed module holds no claim");

    let mut replaced = ModuleRegistry::default();
    let errs = replaced.load(
        vec![
            spec("first", &["shared.tool"], &[]),
            spec("second", &["shared.tool", "own.tool"], &[]),
            spec("third", &["own.tool"], &[]),
        ],
        &|_| None,
        &mut all_ok,
    );
    assert_eq!(errs.len(), 1, "only the conflicting one failed: {errs:?}");
    assert!(replaced.get("third").expect("third").health.is_running(),
            "a later module may take a name the failed one did not keep");
    assert_eq!(replaced.resolve("own.tool").expect("ok").spec.id, "third");

    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0]["error"]["module"], "second");

    // Reversing the registry order reverses who fails, which is what
    // "the second" means.
    let mut rev = ModuleRegistry::default();
    rev.load(
        vec![spec("second", &["shared.tool"], &[]), spec("first", &["shared.tool"], &[])],
        &|_| None,
        &mut all_ok,
    );
    assert!(rev.get("second").expect("s").health.is_running());
    assert_eq!(rev.get("first").expect("f").health, Health::Failed);

    // No conflict when the names differ.
    let mut ok = ModuleRegistry::default();
    let errs = ok.load(
        vec![spec("a", &["a.tool"], &[]), spec("b", &["b.tool"], &[])],
        &|_| None,
        &mut all_ok,
    );
    assert!(errs.is_empty());
    assert!(ok.get("a").expect("a").health.is_running());
    assert!(ok.get("b").expect("b").health.is_running());
}

/// 9. `system.modules` reports id, name, version, enabled, health and the
///    dropped count for every registered module.
#[test]
fn system_modules_tool() {
    let mut reg = ModuleRegistry::default();
    let mut bad = |s: &ModuleSpec| if s.id == "cloud" {
        StartOutcome::Failed("no credentials".into())
    } else {
        StartOutcome::Ok
    };
    let cfg: HashMap<&str, bool> = [("usb_guard", false)].into_iter().collect();
    reg.load(three(), &|id| cfg.get(id).copied(), &mut bad);

    // Drop some events so the counter is non-zero.
    for _ in 0..(CHANNEL_CAPACITY + 7) {
        reg.deliver(&ev("file", "access"));
    }

    let st = reg.status();
    assert_eq!(st.len(), 3, "EVERY registered module, including the off one");

    let by_id: HashMap<&str, &Value> =
        st.iter().map(|m| (m["id"].as_str().unwrap_or(""), m)).collect();

    let c = by_id["compliance"];
    assert_eq!(c["name"], "The compliance module");
    assert_eq!(c["version"], "1.0");
    assert_eq!(c["enabled"], true);
    assert_eq!(c["health"], "running");
    assert_eq!(c["dropped_events"], 7, "the drop counter is reported");
    assert!(c["error"].is_null());

    let cl = by_id["cloud"];
    assert_eq!(cl["health"], "failed");
    assert_eq!(cl["enabled"], true, "it was enabled; it just did not start");
    assert_eq!(cl["error"], "no credentials",
               "the reason is in the status, or 'failed' is unactionable");

    let u = by_id["usb_guard"];
    assert_eq!(u["health"], "disabled");
    assert_eq!(u["enabled"], false);
    assert_eq!(u["dropped_events"], 0);

    // Every field the behaviour lists is present on every module, so the UI
    // never has to handle a missing one.
    for m in &st {
        for k in ["id", "name", "version", "enabled", "health", "dropped_events"] {
            assert!(m.get(k).is_some(), "{} is missing {k}", m["id"]);
        }
    }
}
