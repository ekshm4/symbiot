use serde_json::json;
use std::process::Command;
use symbiotd::{action_reconciliation, store::EventStore};

const DB_ENV: &str = "SYMBIOT_CRASH_FIXTURE_DB";
const KEY_ENV: &str = "SYMBIOT_CRASH_FIXTURE_KEY";

#[test]
fn crash_child_persist_effect_and_exit_before_outcome() {
    let (Some(db), Some(key)) = (std::env::var_os(DB_ENV), std::env::var_os(KEY_ENV)) else {
        return;
    };
    let store = EventStore::open(db.as_ref(), key.to_str().unwrap()).unwrap();
    let journal = store.module("action.reconciliation");
    action_reconciliation::begin(&journal, "cross-process-plan", Some("apply-1"), "2026-10-20T10:00:00Z").unwrap();
    // Represents the external system having committed while the process dies
    // before finish() can persist the observed outcome.
    store.module("crash.fixture.effect").put("applied", &json!({"count":1})).unwrap();
    std::process::exit(73);
}

#[test]
fn restart_after_child_process_crash_keeps_effect_unknown_and_blocks_replay() {
    let dir = std::env::temp_dir().join(format!("symbiot-action-process-crash-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("agent.db");
    let key = "d".repeat(64);
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["crash_child_persist_effect_and_exit_before_outcome", "--exact", "--nocapture"])
        .env(DB_ENV, &db)
        .env(KEY_ENV, &key)
        .output()
        .unwrap();
    assert_eq!(child.status.code(), Some(73), "child process must exit at the crash boundary; stdout={} stderr={}", String::from_utf8_lossy(&child.stdout), String::from_utf8_lossy(&child.stderr));

    let store = EventStore::open(&db, &key).unwrap();
    assert_eq!(store.module("crash.fixture.effect").get("applied").unwrap().unwrap()["count"], 1);
    let journal = store.module("action.reconciliation");
    let rows = action_reconciliation::list(&journal).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["state"], "unknown");
    assert!(action_reconciliation::begin(&journal, "cross-process-plan", Some("apply-1"), "2026-10-20T10:01:00Z").is_err());
    assert_eq!(store.module("crash.fixture.effect").get("applied").unwrap().unwrap()["count"], 1);
    let _ = std::fs::remove_dir_all(dir);
}
