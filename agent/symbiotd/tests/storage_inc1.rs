//! `03-agent/01-runtime/encrypted-storage` behaviours 5, 6 and 7 — the three
//! increment-1 tests. None of the three was implemented before this file.

use serde_json::json;
use symbiotd::store::{
    self, EventStore, Pruned, StoreError, AUDIT_MIN_DAYS, DISK_RESUME_PCT, DISK_STOP_PCT,
};

struct Tmp(std::path::PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn open(tag: &str) -> (Tmp, EventStore) {
    let dir = std::env::temp_dir().join(format!("symbiotd-s1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    let key = store::load_or_create_key(&dir.join("key")).expect("key");
    let s = EventStore::open(&dir.join("events.db"), &key).expect("store");
    (Tmp(dir), s)
}

fn ev(seq: u64, ts: &str) -> serde_json::Value {
    json!({
        "@timestamp": ts,
        "event": {"id": format!("id-{seq}"), "kind": "event", "category": "network",
                  "type": "connection", "action": "start", "outcome": "success",
                  "module": "capture.network", "sequence": seq},
    })
}

// ----------------------------------------- 5. namespace_isolation

/// A `ModuleStore` reaches only its own namespace, and asking for another by
/// name is refused rather than quietly answered with the caller's own data.
#[test]
fn namespace_isolation() {
    let (_t, s) = open("ns");
    let a = s.module("capture.network");
    let b = s.module("pipeline.rules");

    a.put("cursor", &json!(7)).expect("put");
    b.put("cursor", &json!("rules-7")).expect("put");

    // The SAME key in two namespaces holds two different values. If the
    // namespace were ignored, one would have overwritten the other.
    assert_eq!(a.get("cursor").expect("get"), Some(json!(7)));
    assert_eq!(b.get("cursor").expect("get"), Some(json!("rules-7")));

    // Neither can see the other's keys.
    a.put("only-a", &json!(true)).expect("put");
    assert_eq!(b.get("only-a").expect("get"), None, "b must not see a's key");
    assert_eq!(a.keys().expect("keys"), vec!["cursor", "only-a"]);
    assert_eq!(b.keys().expect("keys"), vec!["cursor"]);

    // A delete in one namespace leaves the other's same-named key alone.
    assert!(a.delete("cursor").expect("delete"));
    assert_eq!(a.get("cursor").expect("get"), None);
    assert_eq!(b.get("cursor").expect("get"), Some(json!("rules-7")),
               "deleting a's key must not touch b's");
    assert!(!a.delete("cursor").expect("delete"), "deleting twice reports false");

    // Behaviour 5's refusal, by name and not by accident.
    match b.open_other("capture.network") {
        Err(StoreError::NamespaceForbidden { asked, own }) => {
            assert_eq!(asked, "capture.network");
            assert_eq!(own, "pipeline.rules");
            let msg = StoreError::NamespaceForbidden { asked, own }.to_string();
            assert!(msg.contains("NAMESPACE_FORBIDDEN"), "{msg}");
        }
        Err(e) => panic!("wrong error: {e}"),
        Ok(other) => panic!("reached namespace {}", other.namespace()),
    }
    // Its own namespace is allowed, so the refusal is about the name and not
    // a blanket "no".
    assert_eq!(
        b.open_other("pipeline.rules").expect("own namespace").namespace(),
        "pipeline.rules"
    );
}

// ------------------------------------------- 6. retention_limits

/// Events go by age then oldest-first by size; audit records are floored at
/// 90 days whatever the config says.
#[test]
fn retention_limits() {
    let (_t, s) = open("retention");
    let now = "2026-10-08T12:00:00Z";

    // Three old, two recent.
    s.insert_batch(&[
        ev(1, "2026-01-01T00:00:00Z"),
        ev(2, "2026-02-01T00:00:00Z"),
        ev(3, "2026-03-01T00:00:00Z"),
        ev(4, "2026-10-07T00:00:00Z"),
        ev(5, "2026-10-08T00:00:00Z"),
    ])
    .expect("insert");
    assert_eq!(s.count().expect("count"), 5);

    // 30 days: the three from early in the year go, the two recent stay.
    let p = s.prune(now, 30, u64::MAX, 365, 0).expect("prune");
    assert_eq!(p.events_by_age, 3, "{p:?}");
    assert_eq!(p.events_by_size, 0, "nothing is over the size cap");
    assert_eq!(s.count().expect("count"), 2);
    let left: Vec<u64> = s.query(100, 0).expect("query").iter()
        .map(|e| e["event"]["sequence"].as_u64().expect("sequence")).collect();
    assert_eq!(left, vec![5, 4], "the NEWEST survive, not whichever");

    // A second pass removes nothing: retention is idempotent, or every hourly
    // run would keep eating into data that is inside the window.
    assert_eq!(s.prune(now, 30, u64::MAX, 365, 0).expect("prune"), Pruned::default());

    // The size half, oldest-first. 1000 bytes against a 500-byte cap is 50%
    // over, so half the rows go — and it is the OLDER half.
    s.insert_batch(&[ev(6, "2026-10-08T01:00:00Z"), ev(7, "2026-10-08T02:00:00Z")])
        .expect("insert");
    assert_eq!(s.count().expect("count"), 4);
    let p = s.prune(now, 30, 500, 365, 1000).expect("prune");
    assert_eq!(p.events_by_age, 0);
    assert_eq!(p.events_by_size, 2, "{p:?}");
    let left: Vec<u64> = s.query(100, 0).expect("query").iter()
        .map(|e| e["event"]["sequence"].as_u64().expect("sequence")).collect();
    assert_eq!(left, vec![7, 6], "oldest first means 4 and 5 go, not 6 and 7");

    // Audit: the 90-day floor holds against a config that asks for less.
    s.insert_audit("a-old", "2026-01-01T00:00:00Z", &json!({"action": "old"}))
        .expect("audit");
    s.insert_audit("a-recent", "2026-09-01T00:00:00Z", &json!({"action": "recent"}))
        .expect("audit");
    assert_eq!(s.audit_count().expect("count"), 2);

    // 7 days configured; the floor is 90, so the 37-day-old record SURVIVES.
    let p = s.prune(now, 30, u64::MAX, 7, 0).expect("prune");
    assert_eq!(p.audit, 1, "only the January record is past 90 days: {p:?}");
    assert_eq!(s.audit_count().expect("count"), 1);
    assert!(AUDIT_MIN_DAYS == 90, "the floor the spec names");

    // And a config ABOVE the floor is honoured rather than clamped down to it.
    let p = s.prune("2027-01-01T00:00:00Z", 30, u64::MAX, 3650, 0).expect("prune");
    assert_eq!(p.audit, 0, "3650 days keeps a record 90 days would delete: {p:?}");
    assert_eq!(s.audit_count().expect("count"), 1);
}

// --------------------------------------- 7. disk_full_pause_resume

/// Writes stop under 2% free and resume over 5%, with one event per change.
#[test]
fn disk_full_pause_resume() {
    let (_t, s) = open("disk");
    assert!(DISK_STOP_PCT < DISK_RESUME_PCT, "one threshold would flap");

    assert!(!s.writes_stopped(), "a fresh store is not gated");
    assert!(s.check_space(50.0).is_none(), "no change, no event");
    s.insert_batch(&[ev(1, "2026-10-08T00:00:00Z")]).expect("insert");

    // Under 2%: writes stop and ONE event says so.
    let e = s.check_space(1.5).expect("the gate closing is an event");
    assert_eq!(e["event"]["category"], "agent");
    assert_eq!(e["event"]["type"], "error");
    assert_eq!(e["event"]["action"], "writes_stopped");
    assert_eq!(e["symbiot"]["tags"][0], "disk_full");
    assert_eq!(e["error"]["free_pct"], 1.5);
    assert!(s.writes_stopped());

    // Still closed, and NOT a second event — one per change, or a full disk
    // would produce an event per check forever.
    assert!(s.check_space(1.0).is_none(), "no event while nothing changed");

    // A refused write is an error, not Ok(0): a caller cannot tell Ok(0) from
    // an empty batch and would believe the event was stored.
    match s.insert_batch(&[ev(2, "2026-10-08T00:00:00Z")]) {
        Err(StoreError::WritesStopped) => {}
        Err(e) => panic!("wrong error: {e}"),
        Ok(n) => panic!("the write was accepted ({n}) while the gate was closed"),
    }
    assert_eq!(s.count().expect("count"), 1, "nothing was written");

    // 3% is above the stop threshold but BELOW resume: still closed. This is
    // the whole point of two thresholds.
    assert!(s.check_space(3.0).is_none(), "3% must not reopen the gate");
    assert!(s.writes_stopped(), "3% is below the 5% resume threshold");
    assert!(s.insert_batch(&[ev(3, "2026-10-08T00:00:00Z")]).is_err());

    // Over 5%: open again, with its own event.
    let e = s.check_space(6.0).expect("the gate opening is an event");
    assert_eq!(e["event"]["action"], "writes_resumed");
    assert_eq!(e["symbiot"]["tags"][0], "disk_recovered");
    assert!(!s.writes_stopped());
    s.insert_batch(&[ev(4, "2026-10-08T00:00:00Z")]).expect("writes work again");
    assert_eq!(s.count().expect("count"), 2);

    // Exactly at the boundaries: stop below 2%, resume strictly above 5%.
    assert!(s.check_space(2.0).is_none(), "2.0% free is not below 2%");
    assert!(!s.writes_stopped());
    s.check_space(1.0).expect("closed");
    assert!(s.check_space(5.0).is_none(), "exactly 5% must not reopen the gate");
    assert!(s.writes_stopped());
    assert!(s.check_space(5.01).is_some(), "above 5% reopens the gate");
    assert!(!s.writes_stopped());
}
