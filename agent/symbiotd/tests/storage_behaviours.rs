//! encrypted-storage behaviours 1, 2, 3, 4 and 8.

use serde_json::json;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use symbiotd::store::{load_or_create_key, EventStore, StoreError, KEY_BYTES, MIGRATIONS};

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("symbiotd-test-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).expect("tmpdir");
    p
}

fn ev(seq: u64) -> serde_json::Value {
    json!({
        "@timestamp": "2026-10-05T08:00:00.000000Z",
        "event": {"id": format!("ID{seq:024}"), "sequence": seq, "kind": "event",
                  "category": "process", "type": "start", "action": "exec",
                  "module": "capture.process", "outcome": "success",
                  "ingested": "2026-10-05T08:00:00.001000Z"},
        "agent": {"id": "a", "version": "0.1.0"},
        "host": {"hostname": "h"},
        "symbiot": {"redactions": []},
        "process": {"pid": 100 + seq, "name": "git"}
    })
}

#[test]
fn the_key_is_256_bits_at_0600_in_a_0700_directory() {
    // Behaviour 1.
    let d = tmp("key");
    let keys = d.join("keys");
    let kp = keys.join("storage.key");
    let hex = load_or_create_key(&kp).expect("creates a key");
    assert_eq!(hex.len(), KEY_BYTES * 2, "256 bits as hex");
    assert!(hex.chars().all(|c| c.is_ascii_hexdigit()));

    let m = fs::metadata(&kp).expect("key file").permissions().mode();
    assert_eq!(m & 0o777, 0o600, "key is {:04o}", m & 0o777);
    let dm = fs::metadata(&keys).expect("key dir").permissions().mode();
    assert_eq!(dm & 0o777, 0o700, "key dir is {:04o}", dm & 0o777);

    // Reading it back gives the same key, not a new one.
    assert_eq!(load_or_create_key(&kp).expect("reads"), hex);
}

#[test]
fn two_keys_are_not_the_same_key() {
    // A constant "random" key would pass every other test here.
    let d = tmp("key2");
    let a = load_or_create_key(&d.join("a.key")).expect("a");
    let b = load_or_create_key(&d.join("b.key")).expect("b");
    assert_ne!(a, b);
}

#[test]
fn a_key_readable_by_others_means_storage_refuses_to_open() {
    // Behaviour 2. A key anyone can read is not a key, and opening anyway would
    // be pretending the data is encrypted.
    let d = tmp("perm");
    let kp = d.join("storage.key");
    load_or_create_key(&kp).expect("create");
    fs::set_permissions(&kp, fs::Permissions::from_mode(0o644)).expect("widen");

    match load_or_create_key(&kp) {
        Err(StoreError::KeyPermissions { mode, .. }) => {
            assert_eq!(mode & 0o777, 0o644);
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    // And the message says what the spec says.
    let msg = format!("{}", load_or_create_key(&kp).unwrap_err());
    assert!(msg.contains("storage key permissions too open"), "{msg}");
}

#[test]
fn the_database_cannot_be_read_without_the_key() {
    // Behaviour 3.
    let d = tmp("cipher");
    let db = d.join("events.db");
    let key = load_or_create_key(&d.join("storage.key")).expect("key");
    {
        let s = EventStore::open(&db, &key).expect("open");
        s.insert_batch(&[ev(1)]).expect("insert");
    }
    // Right key: fine.
    let ok = EventStore::open(&db, &key).expect("reopen with the key");
    assert_eq!(ok.count().expect("count"), 1);
    drop(ok);

    // Wrong key: refused.
    let wrong = "0".repeat(64);
    let err = EventStore::open(&db, &wrong);
    assert!(err.is_err(), "a wrong key must not open the database");

    // Plain SQLite must fail when querying the encrypted database without a key.
    let plain=rusqlite::Connection::open(&db).expect("open raw SQLite handle");
    assert!(plain.query_row("SELECT count(*) FROM events",[],|r|r.get::<_,i64>(0)).is_err());

    // No key at all: the file is not a readable SQLite database.
    let raw = fs::read(&db).expect("read bytes");
    assert!(!raw.starts_with(b"SQLite format 3\0"),
            "an encrypted database must not carry the plaintext SQLite header");
}

#[test]
fn migrations_run_once_in_order_and_are_recorded() {
    // Behaviour 4.
    let d = tmp("migrate");
    let db = d.join("events.db");
    let key = load_or_create_key(&d.join("storage.key")).expect("key");

    let s = EventStore::open(&db, &key).expect("open");
    let applied = s.applied_migrations().expect("list");
    let expected: Vec<u32> = MIGRATIONS.iter().map(|m| m.number).collect();
    assert_eq!(applied, expected, "all migrations applied, in order");
    drop(s);

    // Reopening must not re-run them.
    let again = EventStore::open(&db, &key).expect("reopen");
    assert_eq!(again.applied_migrations().expect("list"), expected);
}

#[test]
fn stored_events_round_trip_and_query_newest_first() {
    let d = tmp("query");
    let key = load_or_create_key(&d.join("storage.key")).expect("key");
    let s = EventStore::open(&d.join("events.db"), &key).expect("open");

    let batch: Vec<_> = (1..=10).map(ev).collect();
    assert_eq!(s.insert_batch(&batch).expect("insert"), 10);
    assert_eq!(s.count().expect("count"), 10);
    assert_eq!(s.max_sequence().expect("max"), 10);

    let page = s.query(3, 0).expect("query");
    let seqs: Vec<u64> = page.iter()
        .map(|e| e["event"]["sequence"].as_u64().unwrap()).collect();
    assert_eq!(seqs, vec![10, 9, 8], "newest first");

    // tool-api.md §3 caps the limit at 1000 however much is asked for.
    assert!(s.query(99_999, 0).expect("query").len() <= 1000);

    // after_sequence supports agent-client behaviour 6's backfill.
    let after = s.query(100, 8).expect("query");
    let seqs: Vec<u64> = after.iter()
        .map(|e| e["event"]["sequence"].as_u64().unwrap()).collect();
    assert_eq!(seqs, vec![10, 9]);
}

#[test]
fn the_sequence_resumes_across_a_restart() {
    // normalization behaviour 2 says the sequence is persisted; this is where
    // it is persisted TO.
    let d = tmp("resume");
    let db = d.join("events.db");
    let key = load_or_create_key(&d.join("storage.key")).expect("key");
    {
        let s = EventStore::open(&db, &key).expect("open");
        s.insert_batch(&(1..=7).map(ev).collect::<Vec<_>>()).expect("insert");
    }
    let s = EventStore::open(&db, &key).expect("reopen");
    assert_eq!(s.max_sequence().expect("max"), 7);
}

#[test]
fn the_database_opens_cleanly_after_an_abrupt_stop() {
    // Behaviour 8. A real kill -9 is a VM test (S6 ran one); what is checkable
    // here is that WAL mode is on and the file passes integrity_check after
    // being dropped mid-life without an explicit close.
    let d = tmp("crash");
    let db = d.join("events.db");
    let key = load_or_create_key(&d.join("storage.key")).expect("key");
    {
        let s = EventStore::open(&db, &key).expect("open");
        s.insert_batch(&(1..=50).map(ev).collect::<Vec<_>>()).expect("insert");
        // No close, no checkpoint: just let it go.
    }
    let s = EventStore::open(&db, &key).expect("reopen after an abrupt drop");
    assert!(s.integrity_ok().expect("integrity"), "integrity_check must be ok");
    assert_eq!(s.count().expect("count"), 50, "committed events survive");
}
