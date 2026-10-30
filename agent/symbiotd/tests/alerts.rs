//! Alerts, end to end from a rule match.
//!
//! The ALERTS tab — the inbox, the risk summary, the plain wording, all built
//! and tested on the App side — said "This Agent does not report alerts yet."
//! on a machine that was being watched. The rule engine was built and run
//! against nothing.

use serde_json::{json, Value};
use symbiotd::alert::{fill, risk_label, Alerts};
use symbiotd::alertcmd::Action;
use symbiotd::rules::parse_rules;

const NOW: &str = "2026-10-14T10:00:00.000000Z";
const AGENT: &str = "agent-1";

/// The rules that actually ship.
fn shipped() -> Vec<symbiotd::rules::Rule> {
    let yaml = std::fs::read_to_string("rules/default.yaml").expect("rules/default.yaml");
    let (rules, disabled) = parse_rules(&yaml, "default.yaml");
    assert!(
        disabled.is_empty(),
        "a shipped rule must not be disabled by its own validator: {disabled:?}",
    );
    assert!(!rules.is_empty(), "the file must contain rules");
    rules
}

fn rule(id: &str) -> symbiotd::rules::Rule {
    shipped()
        .into_iter()
        .find(|r| r.id == id)
        .unwrap_or_else(|| panic!("no shipped rule {id}"))
}

/// A process exec event in the shape the /proc poller really emits.
fn exec_event(id: &str, name: &str, exe: &str) -> Value {
    json!({
        "@timestamp": NOW,
        "schema": {"version": "1.0"},
        "agent": {"id": AGENT, "version": "0.1.0"},
        "event": {"id": id, "kind": "event", "category": "process", "type": "start",
                  "action": "exec", "outcome": "success",
                  "module": "capture.process_poll", "sequence": 1},
        "host": {"hostname": "thinkbook"},
        "process": {"pid": 4242, "ppid": 1, "name": name, "executable": exe},
        "user": {"id": 1000},
        "symbiot": {"redactions": []},
    })
}

fn listen_event(id: &str, ip: &str, port: u64) -> Value {
    json!({
        "@timestamp": NOW,
        "schema": {"version": "1.0"},
        "agent": {"id": AGENT, "version": "0.1.0"},
        "event": {"id": id, "kind": "event", "category": "network", "type": "start",
                  "action": "listen", "outcome": "success",
                  "module": "capture.network", "sequence": 2},
        "process": {"pid": 900, "name": "python3", "executable": "/usr/bin/python3"},
        "source": {"ip": ip, "port": port},
        "network": {"direction": "inbound"},
        "symbiot": {"redactions": []},
    })
}

fn matches(r: &symbiotd::rules::Rule, e: &Value) -> bool {
    symbiotd::rules::matches(&r.match_, e, &std::collections::HashMap::new())
}

#[test]
fn every_shipped_rule_parses_and_validates() {
    // A rule file that half-loads is the worst outcome: the Agent starts, the
    // inbox looks normal, and the rule the user was relying on is not there.
    let rules = shipped();
    for r in &rules {
        assert!(r.enabled, "{} ships disabled", r.id);
        assert!((1..=5).contains(&r.output.severity), "{} has severity {}", r.id,
                r.output.severity);
        for k in ["what", "why", "todo"] {
            let line = r.output.summary.get(k)
                .unwrap_or_else(|| panic!("{} has no summary.{k}", r.id));
            // plain-language-guide: under 20 words. A summary that runs long
            // is one the inbox truncates, and the truncated half is usually
            // the part that said what to do.
            assert!(line.split_whitespace().count() <= 20,
                    "{}.{k} is {} words: {line}", r.id, line.split_whitespace().count());
            assert!(!line.is_empty(), "{}.{k} is empty", r.id);
        }
        assert!(r.output.technical.is_some(), "{} has no technical line", r.id);
        // Every shipped rule dedupes. Without a group key one noisy program
        // fills the inbox and the inbox becomes the thing a user closes.
        assert!(r.output.group_key.is_some(), "{} has no group_key", r.id);
    }
}

#[test]
fn the_tmp_rule_fires_on_tmp_and_not_on_usr_bin() {
    let r = rule("program-ran-from-tmp");
    assert!(matches(&r, &exec_event("e1", "x", "/tmp/x")));
    assert!(matches(&r, &exec_event("e1", "curl", "/tmp/.hidden/curl")));
    assert!(!matches(&r, &exec_event("e1", "curl", "/usr/bin/curl")));
    // Not a path that merely CONTAINS /tmp/ further along: `starts_with`, so
    // `/home/ek/tmp/script` is not a world-writable exec.
    assert!(!matches(&r, &exec_event("e1", "s", "/home/ek/tmp/script")));
}

#[test]
fn the_hidden_directory_rule_only_fires_outside_home() {
    // This rule first shipped as "any hidden directory, minus a list of known
    // developer paths". Run against a real machine for ten minutes it raised
    // one alert with a group count of 68, every one of them npm out of
    // `~/.volta` — a version manager that was not on the list and never
    // could be, because there is always another tool.
    //
    // A dot-directory under $HOME is not hiding anything: that is what
    // dotfiles ARE. Under /opt, /var or /tmp there is no dotfile convention,
    // so a dot is concealment. The rule is narrowed to where the signal is.
    let r = rule("program-ran-from-a-hidden-system-directory");
    for suspicious in ["/opt/.hidden/x", "/var/tmp/.x/y", "/usr/local/.s/bin/z"] {
        assert!(matches(&r, &exec_event("e1", "x", suspicious)),
                "{suspicious} must alert");
    }
    for ordinary in [
        "/home/ek/.local/bin/rtk",
        "/home/ek/.cargo/bin/cargo",
        "/home/ek/.volta/tools/image/node/22.16.0/bin/node",
        "/home/ek/.secret/whatever",
        "/root/.cache/x",
    ] {
        assert!(!matches(&r, &exec_event("e1", "x", ordinary)),
                "{ordinary} must not alert");
    }
    // And an unhidden system path is still not a match.
    assert!(!matches(&r, &exec_event("e1", "x", "/usr/bin/curl")));
}

#[test]
fn the_listener_rule_ignores_loopback() {
    // Loopback listeners are how most local software works: a database, a dev
    // server, a language server. Only a port other machines can reach is
    // worth a line in the inbox.
    let r = rule("new-listening-port");
    assert!(matches(&r, &listen_event("e1", "0.0.0.0", 8080)));
    assert!(matches(&r, &listen_event("e1", "192.168.1.50", 5432)));
    assert!(!matches(&r, &listen_event("e1", "127.0.0.1", 5432)));
    assert!(!matches(&r, &listen_event("e1", "::1", 5432)));
}

#[test]
fn an_alert_carries_everything_the_schema_requires() {
    let mut a = Alerts::default();
    let (alert, is_new) = a.observe(
        &rule("program-ran-from-tmp"),
        &exec_event("ev-1", "miner", "/tmp/miner"),
        AGENT,
        NOW,
    );
    assert!(is_new);

    assert_eq!(alert["schema"]["version"], "1.0");
    assert_eq!(alert["alert"]["status"], "open");
    assert_eq!(alert["alert"]["severity"], 3);
    assert_eq!(alert["alert"]["risk_label"], "WATCH", "derived from severity");
    assert_eq!(alert["alert"]["category"], "malware");
    assert_eq!(alert["alert"]["confidence"], "medium");
    assert_eq!(alert["detector"]["type"], "rule");
    assert_eq!(alert["detector"]["id"], "program-ran-from-tmp");
    assert!(!alert["detector"]["version"].as_str().unwrap().is_empty());
    assert_eq!(alert["agent"]["id"], AGENT);

    // The summary is FILLED from the event, not left as a template.
    assert_eq!(alert["summary"]["what"],
               "miner ran from /tmp, a folder anything can write to.");
    assert!(alert["summary"]["why"].as_str().unwrap().contains("Malware"));
    assert!(alert["summary"]["todo"].as_str().unwrap().contains("suspicious"));
    assert!(!alert["summary"]["what"].as_str().unwrap().contains('{'),
            "a brace left on screen reads as a bug");

    assert_eq!(alert["technical"]["title"],
               "exec from world-writable path: /tmp/miner (pid 4242)");

    // Evidence: the id AND a copy of the event, because the alert has to
    // still mean something after retention prunes the event.
    assert_eq!(alert["evidence"]["event_ids"][0], "ev-1");
    assert_eq!(alert["evidence"]["primary"]["process"]["name"], "miner");

    // Entities are NESTED, which is how the App's own type reads
    // `alert-schema.md` §1 — and how JSON normally reads a dotted path. They
    // were flat (`{"process.name": …}`) until the App's types rejected them,
    // at which point a typed client would have dropped every entity
    // silently, because the field is optional.
    assert_eq!(alert["entities"]["process"]["name"], "miner");
    assert_eq!(alert["entities"]["process"]["pid"], 4242);
    assert!(alert["entities"]["destination"].is_null(),
            "no address was involved, so no destination group is listed");
}

#[test]
fn risk_labels_follow_severity_and_nothing_else() {
    assert_eq!(risk_label(1), "FYI");
    assert_eq!(risk_label(2), "WATCH");
    assert_eq!(risk_label(3), "WATCH");
    assert_eq!(risk_label(4), "ACT NOW");
    assert_eq!(risk_label(5), "ACT NOW");
}

#[test]
fn suggested_actions_are_copied_and_never_executed() {
    // D-017. The rule proposes; the App turns it into a plan through
    // `actions.plan`, where a human sees it. The Agent adds nothing.
    let mut a = Alerts::default();
    let (alert, _) = a.observe(&rule("new-listening-port"),
                               &listen_event("ev-1", "0.0.0.0", 8080), AGENT, NOW);
    let acts = alert["suggested_actions"].as_array().expect("an array");
    assert_eq!(acts.len(), 1);
    assert_eq!(acts[0]["tool"], "response.block_ip");
    assert_eq!(acts[0]["label"], "Block incoming");
    // And the rule that proposes nothing gets an empty array, not a
    // fabricated suggestion.
    let (plain, _) = a.observe(&rule("program-ran-from-tmp"),
                               &exec_event("ev-2", "x", "/tmp/x"), AGENT, NOW);
    assert_eq!(plain["suggested_actions"].as_array().unwrap().len(), 0);
}

#[test]
fn a_repeat_match_updates_the_alert_instead_of_making_another() {
    // §2.3. Without this, a script in a loop produces a thousand alerts and
    // the inbox becomes the thing a user closes without reading.
    let mut a = Alerts::default();
    let r = rule("program-ran-from-tmp");
    let (first, new1) = a.observe(&r, &exec_event("ev-1", "x", "/tmp/x"), AGENT, NOW);
    assert!(new1);
    let later = "2026-10-14T10:05:00.000000Z";
    let (second, new2) = a.observe(&r, &exec_event("ev-2", "x", "/tmp/x"), AGENT, later);
    assert!(!new2, "the same program from the same path is the same finding");

    assert_eq!(first["alert"]["id"], second["alert"]["id"]);
    assert_eq!(second["group"]["count"], 2);
    assert_eq!(second["alert"]["updated"], later, "updated moves");
    assert_eq!(second["alert"]["created"], NOW, "created does not");
    assert_eq!(second["evidence"]["event_ids"].as_array().unwrap().len(), 2);
    assert_eq!(a.len(), 1, "one alert, not two");

    // A DIFFERENT path is a different finding.
    let (other, new3) = a.observe(&r, &exec_event("ev-3", "y", "/tmp/y"), AGENT, later);
    assert!(new3);
    assert_ne!(other["alert"]["id"], first["alert"]["id"]);
    assert_eq!(a.len(), 2);
}

#[test]
fn an_acknowledged_alert_keeps_absorbing_matches() {
    // "I have seen it, I am on it" is not "it is dealt with". Releasing the
    // group key on acknowledgement raised a NEW alert every time the same
    // thing was re-detected — found by acknowledging this machine's sshd
    // listener, restarting, and watching a second alert open for the port
    // that had just been acknowledged. That is exactly the noise
    // acknowledging exists to stop.
    let mut a = Alerts::default();
    let r = rule("program-ran-from-tmp");
    let (first, _) = a.observe(&r, &exec_event("ev-1", "x", "/tmp/x"), AGENT, NOW);
    let id = first["alert"]["id"].as_str().unwrap().to_string();
    a.set_status(&id, Action::Ack, "human:ek", NOW).expect("ack");

    let (again, is_new) = a.observe(&r, &exec_event("ev-2", "x", "/tmp/x"), AGENT, NOW);
    assert!(!is_new, "an acknowledged alert still absorbs its own group");
    assert_eq!(again["alert"]["id"], id);
    assert_eq!(again["group"]["count"], 2);
    assert_eq!(a.len(), 1);
    // And it stays acknowledged: a new match is not a reason to reopen
    // something the user is already working on.
    assert_eq!(again["alert"]["status"], "acknowledged");
}

#[test]
fn a_match_after_the_alert_was_resolved_opens_a_new_one() {
    // The thing happened AGAIN after someone said it was handled. Quietly
    // incrementing a count on a resolved alert would hide exactly the event
    // that disproves the resolution.
    let mut a = Alerts::default();
    let r = rule("program-ran-from-tmp");
    let (first, _) = a.observe(&r, &exec_event("ev-1", "x", "/tmp/x"), AGENT, NOW);
    let id = first["alert"]["id"].as_str().unwrap().to_string();

    let resolved = a.set_status(&id, Action::Resolve, "human:ek", NOW).expect("resolve");
    assert_eq!(resolved["alert"]["status"], "resolved");

    let (again, is_new) = a.observe(&r, &exec_event("ev-2", "x", "/tmp/x"), AGENT, NOW);
    assert!(is_new, "a resolved alert must not absorb a new match");
    assert_ne!(again["alert"]["id"], id);
    assert_eq!(a.len(), 2);
}

#[test]
fn query_filters_and_orders_by_when_it_last_happened() {
    let mut a = Alerts::default();
    a.observe(&rule("program-ran-from-tmp"), &exec_event("e1", "x", "/tmp/x"), AGENT,
              "2026-10-14T10:00:00Z");
    a.observe(&rule("new-listening-port"), &listen_event("e2", "0.0.0.0", 80), AGENT,
              "2026-10-14T10:01:00Z");

    let all = a.query(None, None, None, 10);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["detector"]["id"], "new-listening-port", "newest first");

    // An old alert that fired again goes to the top: it is the one a reader
    // wants, and ordering by `created` would bury it.
    a.observe(&rule("program-ran-from-tmp"), &exec_event("e3", "x", "/tmp/x"), AGENT,
              "2026-10-14T10:02:00Z");
    assert_eq!(a.query(None, None, None, 10)[0]["detector"]["id"],
               "program-ran-from-tmp");

    assert_eq!(a.query(Some("open"), None, None, 10).len(), 2);
    assert_eq!(a.query(Some("resolved"), None, None, 10).len(), 0);
    assert_eq!(a.query(None, Some(3), None, 10).len(), 2);
    assert_eq!(a.query(None, Some(4), None, 10).len(), 0, "neither is ACT NOW");
    assert_eq!(a.query(None, None, Some("malware"), 10).len(), 1);
    assert_eq!(a.query(None, None, None, 1).len(), 1, "the limit applies");
}

#[test]
fn only_a_human_may_call_something_a_false_positive() {
    // `alertcmd` owns the rule; this is the assertion that the store routes
    // through it rather than setting the field itself.
    let mut a = Alerts::default();
    let (alert, _) = a.observe(&rule("program-ran-from-tmp"),
                               &exec_event("e1", "x", "/tmp/x"), AGENT, NOW);
    let id = alert["alert"]["id"].as_str().unwrap().to_string();
    let e = a
        .set_status(&id, Action::FalsePositive, "copilot:ai", NOW)
        .expect_err("an AI must not mark a finding wrong");
    assert_eq!(e.code(), "DENIED_BY_ACTOR");
    a.set_status(&id, Action::FalsePositive, "human:ek", NOW).expect("a human may");
}

#[test]
fn an_unknown_alert_id_is_not_found() {
    let mut a = Alerts::default();
    assert_eq!(
        a.set_status("alert-999", Action::Ack, "human:ek", NOW)
            .expect_err("no such alert")
            .code(),
        "NOT_FOUND",
    );
}

#[test]
fn a_template_cannot_be_steered_by_the_data_it_renders() {
    // P5. A program named `{user.id}` must not have its name expanded into
    // something else: substitution is ONE pass and the result is never
    // re-scanned.
    let e = exec_event("e1", "{user.id}", "/tmp/{user.id}");
    assert_eq!(fill("ran {process.name}", &e), "ran {user.id}");
    // A field the event does not carry says so rather than leaving a brace.
    assert_eq!(fill("by {file.path}", &e), "by (unknown)");
    // An unclosed brace is kept as written rather than swallowing the line.
    assert_eq!(fill("half {process.name", &e), "half {process.name");
    assert_eq!(fill("no placeholders", &e), "no placeholders");
}

// ---------------------------------------------------------------- persistence

/// An encrypted store in a temp dir, as the daemon opens it.
fn store(tag: &str) -> (std::path::PathBuf, symbiotd::store::EventStore) {
    let dir = std::env::temp_dir().join(format!("symbiotd-alerts-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    let key = symbiotd::store::load_or_create_key(&dir.join("key")).expect("key");
    let s = symbiotd::store::EventStore::open(&dir.join("events.db"), &key).expect("open");
    (dir, s)
}

#[test]
fn an_acknowledgement_survives_a_restart() {
    // The inbox losing a triage decision on restart is worse than losing the
    // alert: the user dealt with it, and it comes back demanding to be dealt
    // with again. That is how a list stops being trusted.
    let (dir, st) = store("ack");
    let r = rule("program-ran-from-tmp");

    let id = {
        let mut a = Alerts::default();
        let (alert, _) = a.observe(&r, &exec_event("e1", "x", "/tmp/x"), AGENT, NOW);
        let id = alert["alert"]["id"].as_str().unwrap().to_string();
        a.set_status(&id, Action::Ack, "human:ek", NOW).expect("ack");
        a.save(&st.module("alerts")).expect("save");
        id
    };

    let back = Alerts::load(&st.module("alerts"));
    assert_eq!(back.len(), 1);
    let got = back.get(&id).expect("the alert is still there");
    assert_eq!(got["alert"]["status"], "acknowledged", "and still acknowledged");
    assert_eq!(got["summary"]["what"], "x ran from /tmp, a folder anything can write to.");
    // The history survives too: "who closed this and when" is the question
    // asked after the fact.
    assert_eq!(got["alert"]["history"][0]["actor"], "human:ek");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_id_is_never_reused_after_a_restart() {
    // A reused alert id means a triage decision recorded against the wrong
    // finding — and the audit log would then certify it. The counter is
    // persisted rather than derived from the highest id present, because
    // deriving it would reuse the id of an alert that had been pruned.
    let (dir, st) = store("ids");
    let r = rule("program-ran-from-tmp");

    {
        let mut a = Alerts::default();
        for i in 0..3 {
            a.observe(&r, &exec_event("e", "x", &format!("/tmp/x{i}")), AGENT, NOW);
        }
        a.save(&st.module("alerts")).expect("save");
    }

    let mut back = Alerts::load(&st.module("alerts"));
    assert_eq!(back.len(), 3);
    let (fresh, is_new) = back.observe(&r, &exec_event("e4", "x", "/tmp/x9"), AGENT, NOW);
    assert!(is_new);
    assert_eq!(fresh["alert"]["id"], "alert-000004", "the counter continued");
    // Saved, because the persisted counter only advances when something is
    // written — which is why the daemon saves after every batch that raised
    // an alert and after every triage, not on a timer.
    back.save(&st.module("alerts")).expect("save");

    // Even with every stored alert deleted, the counter does not restart: the
    // ids those alerts used are still referenced by audit records.
    let m = st.module("alerts");
    for k in m.keys().unwrap() {
        if k != "next_id" {
            m.delete(&k).unwrap();
        }
    }
    let mut empty = Alerts::load(&st.module("alerts"));
    assert!(empty.is_empty());
    let (after, _) = empty.observe(&r, &exec_event("e5", "x", "/tmp/z"), AGENT, NOW);
    assert_eq!(after["alert"]["id"], "alert-000005", "not alert-000001 again");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_resolved_alert_does_not_claim_its_group_after_a_restart() {
    // Same rule as while running: the thing happening again after it was
    // called handled is news, so it opens a new alert rather than bumping a
    // count on the resolved one.
    let (dir, st) = store("groups");
    let r = rule("program-ran-from-tmp");

    {
        let mut a = Alerts::default();
        let (alert, _) = a.observe(&r, &exec_event("e1", "x", "/tmp/x"), AGENT, NOW);
        let id = alert["alert"]["id"].as_str().unwrap().to_string();
        a.set_status(&id, Action::Resolve, "human:ek", NOW).expect("resolve");
        a.save(&st.module("alerts")).expect("save");
    }

    let mut back = Alerts::load(&st.module("alerts"));
    let (again, is_new) = back.observe(&r, &exec_event("e2", "x", "/tmp/x"), AGENT, NOW);
    assert!(is_new, "a resolved alert must not absorb a match after a restart either");
    assert_eq!(back.len(), 2);
    assert_eq!(again["group"]["count"], 1);

    // An ACKNOWLEDGED one keeps its group across a restart, which is the
    // case that bit: a restart must not turn a finding the user is already
    // working on into a new alert.
    let (ackd, _) = back.observe(&r, &exec_event("ea", "z", "/tmp/z"), AGENT, NOW);
    let ack_id = ackd["alert"]["id"].as_str().unwrap().to_string();
    back.set_status(&ack_id, Action::Ack, "human:ek", NOW).expect("ack");
    back.save(&st.module("alerts")).expect("save");
    let mut after_ack = Alerts::load(&st.module("alerts"));
    let (same_ack, new_ack) = after_ack.observe(&r, &exec_event("eb", "z", "/tmp/z"), AGENT, NOW);
    assert!(!new_ack, "an acknowledged alert keeps its group across a restart");
    assert_eq!(same_ack["alert"]["id"], ack_id);

    // An OPEN one still does claim its group, so a restart does not turn one
    // noisy finding into a new alert every few seconds.
    let (open_alert, _) = back.observe(&r, &exec_event("e3", "y", "/tmp/y"), AGENT, NOW);
    let open_id = open_alert["alert"]["id"].as_str().unwrap().to_string();
    back.save(&st.module("alerts")).expect("save");
    let mut third = Alerts::load(&st.module("alerts"));
    let (same, is_new3) = third.observe(&r, &exec_event("e4", "y", "/tmp/y"), AGENT, NOW);
    assert!(!is_new3, "an open alert keeps its group across a restart");
    assert_eq!(same["alert"]["id"], open_id);
    assert_eq!(same["group"]["count"], 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unreadable_row_is_skipped_rather_than_fatal() {
    // One corrupt alert must not keep the Agent from starting. The count it
    // is missing from is visible; a daemon that refuses to boot is not.
    let (dir, st) = store("corrupt");
    let m = st.module("alerts");
    m.put("alert-000001", &json!({"alert": {"id": "alert-000001", "status": "open"}}))
        .expect("put");
    m.put("alert-000002", &json!({"not": "an alert"})).expect("put");
    m.put("next_id", &json!(2)).expect("put");

    let back = Alerts::load(&st.module("alerts"));
    assert_eq!(back.len(), 1, "the readable one loaded");
    assert!(back.get("alert-000001").is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------- audit chain

#[test]
fn the_audit_chain_still_verifies_after_being_read_back() {
    // This is what `verify` is FOR. Records written by `append` in one
    // process cannot be broken; a chain is only worth checking once it has
    // come back from disk, and if serialisation reorders or alters a single
    // byte the chain breaks — which is indistinguishable from tampering.
    let (dir, st) = store("audit");
    let mut log = symbiotd::audit::AuditLog::from_records(Vec::new(), None);
    for i in 0..12 {
        log.append("plan.created", &format!("plan-{i:04}"), "human:ek", NOW,
                   json!({"steps": i, "nested": {"a": [1, 2, {"b": "c"}]}}));
    }
    assert!(matches!(log.verify(), symbiotd::audit::VerifyResult::Ok));
    log.save(&st.module("audit")).expect("save");

    let back = symbiotd::audit::AuditLog::load(&st.module("audit"));
    assert_eq!(back.len(), 12, "every record came back");
    assert!(matches!(back.verify(), symbiotd::audit::VerifyResult::Ok),
            "the chain must verify after a round trip through the store");
    // In ORDER: each hash covers the one before it, and the keys are
    // zero-padded precisely so "10" does not sort before "9".
    for (i, r) in back.records().iter().enumerate() {
        assert_eq!(r["subject"], format!("plan-{i:04}"), "record {i} is out of order");
    }
    assert_eq!(back.last_hash(), log.last_hash());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn saving_twice_appends_rather_than_rewriting() {
    // A hash chain is append-only. The second save must write only the rows
    // that are not there yet — and the chain must still verify, which it
    // would not if an earlier row had been rewritten with a new hash.
    let (dir, st) = store("append");
    let mut log = symbiotd::audit::AuditLog::from_records(Vec::new(), None);
    log.append("plan.created", "p1", "human:ek", NOW, json!({}));
    log.save(&st.module("audit")).expect("save");
    assert_eq!(st.module("audit").keys().unwrap().len(), 1);

    log.append("plan.confirmed", "p1", "human:ek", NOW, json!({}));
    log.append("step.ran", "p1", "human:ek", NOW, json!({}));
    log.save(&st.module("audit")).expect("save again");

    let back = symbiotd::audit::AuditLog::load(&st.module("audit"));
    assert_eq!(back.len(), 3);
    assert!(matches!(back.verify(), symbiotd::audit::VerifyResult::Ok));
    assert_eq!(back.records()[0]["kind"], "plan.created");
    assert_eq!(back.records()[2]["kind"], "step.ran");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_hole_in_the_stored_chain_stops_the_load_instead_of_closing_over_it() {
    // Skipping an unreadable row would renumber everything after it and
    // report a chain that verifies — the one answer this must never give
    // about a log with a hole in it. The records up to the hole are
    // returned, so what IS vouched for is still vouched for.
    let (dir, st) = store("hole");
    let mut log = symbiotd::audit::AuditLog::from_records(Vec::new(), None);
    for i in 0..5 {
        log.append("plan.created", &format!("p{i}"), "human:ek", NOW, json!({}));
    }
    log.save(&st.module("audit")).expect("save");
    // Corrupt the third row the way a partial write would.
    st.module("audit").put("00000002", &json!({"kind": "plan.created"})).expect("put");

    let back = symbiotd::audit::AuditLog::load(&st.module("audit"));
    assert_eq!(back.len(), 2, "the load stops at the hole");
    assert!(matches!(back.verify(), symbiotd::audit::VerifyResult::Ok),
            "and what came back is a sound chain, not a half one claiming to be whole");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_tampered_row_is_caught_on_the_way_back_in() {
    // Someone edits the database. The chain has to notice, name the first
    // broken record, and say which half failed.
    let (dir, st) = store("tamper");
    let mut log = symbiotd::audit::AuditLog::from_records(Vec::new(), None);
    for i in 0..4 {
        log.append("step.ran", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    log.save(&st.module("audit")).expect("save");

    // Change what a record SAYS, keeping its hash — the edit a tamperer
    // would actually make.
    let mut r2: Value = st.module("audit").get("00000002").unwrap().unwrap();
    r2["actor"] = json!("human:someone-else");
    st.module("audit").put("00000002", &r2).expect("put");

    let back = symbiotd::audit::AuditLog::load(&st.module("audit"));
    assert_eq!(back.len(), 4, "the row still parses, so it still loads");
    let v = back.verify();
    assert!(!matches!(v, symbiotd::audit::VerifyResult::Ok), "the edit must be caught");
    assert_eq!(back.checked(v), 2, "two records verified before the break");
    // The back-link still matches, so this is a CONTENT break: that record
    // was altered, rather than the chain being cut. Different incidents.
    assert_eq!(back.break_kind(v), Some("content"));
    assert_eq!(back.broken_id(v).as_deref(), r2["id"].as_str());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pruning_the_audit_chain_leaves_it_verifiable() {
    // The property that matters. A raw `DELETE … WHERE ts < …` would leave a
    // log that no longer verifies, and the next startup would report
    // retention doing its job as tampering. `prune_oldest` records the last
    // pruned hash and chains a `segment_pruned` marker from it, so the
    // survivor verifies end to end.
    let (dir, st) = store("prune");
    let mut log = symbiotd::audit::AuditLog::from_records(Vec::new(), None);
    for i in 0..20 {
        log.append("step.ran", &format!("p{i}"), "human:ek", NOW, json!({"i": i}));
    }
    log.save(&st.module("audit")).expect("save");

    let marker = log.prune_to(5, NOW).expect("something was pruned");
    assert_eq!(marker["kind"], "segment_pruned");
    assert_eq!(marker["details"]["records_removed"], 15);
    // 5 kept plus the marker itself, which is a record.
    assert_eq!(log.len(), 6);
    assert!(matches!(log.verify(), symbiotd::audit::VerifyResult::Ok),
            "the pruned chain must verify in memory");

    // And across the store. `rewrite`, not `save`: the surviving records'
    // indices have shifted, so appending by count would key them wrongly.
    log.rewrite(&st.module("audit")).expect("rewrite");
    let back = symbiotd::audit::AuditLog::load(&st.module("audit"));
    assert_eq!(back.len(), 6);
    assert!(matches!(back.verify(), symbiotd::audit::VerifyResult::Ok),
            "and it must still verify after being read back");
    // The marker is last, and it names what went.
    assert_eq!(back.records()[5]["kind"], "segment_pruned");
    assert_eq!(back.records()[0]["subject"], "p15", "the oldest kept record");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pruning_below_the_cap_does_nothing_at_all() {
    // Not "removes zero records and appends a marker": a marker for a prune
    // that pruned nothing would grow the log every pass, which is the
    // opposite of retention.
    let mut log = symbiotd::audit::AuditLog::from_records(Vec::new(), None);
    for i in 0..3 {
        log.append("step.ran", &format!("p{i}"), "human:ek", NOW, json!({}));
    }
    assert!(log.prune_to(5, NOW).is_none());
    assert!(log.prune_to(3, NOW).is_none(), "exactly at the cap is not over it");
    assert_eq!(log.len(), 3, "and nothing was appended");
}

#[test]
fn rules_list_shows_the_ones_that_failed_to_load_too() {
    // Behaviour 1. A file that half-loads is the worst outcome: the Agent
    // starts, the list looks normal, and the rule the user was relying on is
    // simply not there. Listed WITH its error, it is visibly missing.
    let yaml = std::fs::read_to_string("rules/default.yaml").expect("rules");
    let (ok, _) = parse_rules(&yaml, "default.yaml");
    let broken = symbiotd::rules::DisabledRule {
        id: "r-broken".into(),
        error: "match: unknown operator \"maybe\"".into(),
    };
    let set = symbiotd::rules::RuleSet::new(ok, vec![broken]);

    let v = set.to_json();
    assert_eq!(v["enabled"], 3);
    assert_eq!(v["disabled"], 1);
    let items = v["items"].as_array().expect("items");
    assert_eq!(items.len(), 4, "three that loaded and one that did not");

    let failed = items.iter().find(|i| i["id"] == "r-broken").expect("the broken one");
    assert_eq!(failed["enabled"], false);
    assert!(failed["error"].as_str().unwrap().contains("unknown operator"),
            "the REASON travels with it, or the row says only that something is wrong");

    // A working rule carries what a reader needs: what it would say, how bad,
    // and what kind of thing it is.
    let tmp = items.iter().find(|i| i["id"] == "program-ran-from-tmp").expect("the tmp rule");
    assert_eq!(tmp["enabled"], true);
    assert_eq!(tmp["mode"], "alert");
    assert_eq!(tmp["severity"], 3);
    assert_eq!(tmp["alert_category"], "malware");
    assert!(tmp["what"].as_str().unwrap().contains("/tmp"));
    assert!(tmp["error"].is_null());
    // The match condition is NOT in it: a nested boolean tree on screen
    // teaches nobody anything.
    assert!(tmp["match"].is_null());
}

#[test]
fn an_empty_ruleset_answers_none_rather_than_panicking() {
    // `RuleSet::default()` is what `WriteState` starts with before the daemon
    // hands over the loaded set, and what `mem::take` leaves behind for the
    // length of a pump turn. Either way it has to answer.
    let v = symbiotd::rules::RuleSet::default().to_json();
    assert_eq!(v["enabled"], 0);
    assert_eq!(v["items"].as_array().unwrap().len(), 0);
}

#[test]
fn missing_named_lists_never_turn_negation_or_suppression_into_a_live_alert() {
    use std::collections::HashMap;
    use symbiotd::alert::detect;
    use symbiotd::rules::RuleSet;

    let yaml = r#"
- id: list.negated
  category: process
  match:
    not: { field: destination.ip, op: in_list, value: known_ips }
  output: { severity: 3, category: intrusion }
- id: list.suppressed
  category: process
  match: { field: process.name, op: eq, value: curl }
  suppress:
    - { field: destination.ip, op: in_list, value: allowed_ips }
  output: { severity: 3, category: intrusion }
"#;
    let (parsed, disabled) = parse_rules(yaml, "list-coverage.yaml");
    assert!(disabled.is_empty(), "{disabled:?}");
    let malformed = yaml.replace("value: known_ips", "value: []");
    let (_, rejected) = parse_rules(&malformed, "list-coverage.yaml");
    assert!(rejected.iter().any(|rule| rule.id == "list.negated"));
    let rules = RuleSet::new(parsed, disabled);
    let mut event = exec_event("list-event", "curl", "/usr/bin/curl");
    event["destination"] = json!({"ip":"203.0.113.9"});

    let mut alerts = Alerts::default();
    assert!(detect(
        &mut alerts,
        &rules,
        &HashMap::new(),
        &[event.clone()],
        AGENT,
        NOW
    )
    .is_empty());

    // A present but empty list is available evidence. The negated rule and
    // the unsuppressed rule can now make their ordinary decisions.
    let lists = HashMap::from([
        ("known_ips".to_string(), Vec::<String>::new()),
        ("allowed_ips".to_string(), Vec::<String>::new()),
    ]);
    let mut alerts = Alerts::default();
    let generated = detect(&mut alerts, &rules, &lists, &[event.clone()], AGENT, NOW);
    assert_eq!(generated.len(), 2);

    let lists = HashMap::from([
        ("known_ips".to_string(), vec!["203.0.113.9".to_string()]),
        ("allowed_ips".to_string(), vec!["203.0.113.9".to_string()]),
    ]);
    let mut alerts = Alerts::default();
    assert!(detect(&mut alerts, &rules, &lists, &[event], AGENT, NOW).is_empty());
}
