//! Normalization behaviours 6 and 7 — the pipeline's ordering.
//!
//! These are the two claims nothing could test while the pipeline lived inline
//! in `bin/symbiotd.rs`:
//!
//!   6. stored events are written in batches (<= 500) and are queryable.
//!   7. every stored event is published to matching live subscriptions AFTER
//!      enrichment.
//!
//! Both orderings fail silently if they break. Publishing before storing gives
//! a subscriber an event that `events.query` cannot return, so the live view
//! and the history disagree. Publishing the raw event gives the App something
//! with no sequence and no id, which it cannot place in order.

use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

use symbiotd::normalize::Normalizer;
use symbiotd::pipeline::{pump, BATCH_MAX};
use symbiotd::queue::{EventQueue, QueueConfig};
use symbiotd::store::{self, EventStore};
use symbiotd::subs::{Filter, SubscriptionSet};

struct Rig {
    queue: Arc<EventQueue>,
    normalizer: Normalizer,
    store: Arc<Mutex<EventStore>>,
    live: Arc<Mutex<Vec<Arc<Mutex<SubscriptionSet>>>>>,
    dir: std::path::PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn rig(tag: &str) -> Rig {
    rig_with_config(tag, QueueConfig::default())
}

fn rig_with_config(tag: &str, config: QueueConfig) -> Rig {
    let dir = std::env::temp_dir().join(format!("symbiotd-pipe-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let key = store::load_or_create_key(&dir.join("key")).expect("key");
    let st = EventStore::open(&dir.join("events.db"), &key).expect("store");
    Rig {
        queue: EventQueue::new(config),
        normalizer: Normalizer::new("agent-1", "0.1.0", "host-1", 0),
        store: Arc::new(Mutex::new(st)),
        live: Arc::new(Mutex::new(Vec::new())),
        dir,
    }
}

/// A producer-shaped event. `@timestamp` is one of the six fields
/// `normalize::REQUIRED` demands — omitting it had every event in these tests
/// rejected before reaching the store, which is behaviour 1 working correctly
/// on a fixture that was wrong.
fn a_process_event(pid: i64) -> Value {
    json!({
        "@timestamp": "2026-10-06T00:00:00Z",
        "event": {"kind": "event", "category": "process", "type": "start",
                  "action": "exec", "outcome": "success", "module": "test"},
        "process": {"pid": pid, "name": "true", "executable": "/bin/true"},
    })
}

fn turn(r: &Rig) -> symbiotd::pipeline::PumpStats {
    // `None`: these tests are about the event path's ORDER, and detection
    // has its own suite.
    pump(
        &r.queue,
        &r.normalizer,
        &r.store,
        &r.live,
        None,
        "2026-10-06T00:00:00Z",
        None,
    )
}

// ------------------------------------------- behaviour 6: batched visibility

#[test]
fn a_batch_is_queryable_once_the_turn_completes() {
    let r = rig("visible");
    for pid in 1..=10 {
        assert!(r.queue.emit("process", "start", a_process_event(pid)));
    }
    // Nothing is queryable before the turn: the queue is not the store.
    assert_eq!(r.store.lock().unwrap().count().unwrap(), 0);

    let st = turn(&r);
    assert_eq!(st.drained, 10);
    assert_eq!(st.store_error, None, "the store refused the batch");
    assert_eq!(st.stored, 10);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), 10);

    // And queryable through the same path the tool API uses.
    let rows = r.store.lock().unwrap().query(1000, 0).expect("query");
    assert_eq!(rows.len(), 10);
}

#[test]
fn one_turn_takes_at_most_the_batch_maximum() {
    let r = rig("batchmax");
    // More than a batch, so the cap is actually exercised rather than assumed.
    let total = BATCH_MAX + 25;
    let mut accepted = 0;
    for pid in 0..total as i64 {
        if r.queue.emit("process", "start", a_process_event(pid)) {
            accepted += 1;
        }
    }
    assert!(
        accepted > BATCH_MAX,
        "the queue must hold more than one batch for this test to mean anything"
    );

    let first = turn(&r);
    assert_eq!(
        first.drained, BATCH_MAX,
        "a turn must not drain past the cap"
    );
    let second = turn(&r);
    assert!(second.drained > 0, "the remainder must still be there");
    assert_eq!(
        first.stored + second.stored,
        r.store.lock().unwrap().count().unwrap() as usize
    );
}

#[test]
fn an_empty_queue_is_a_no_op_rather_than_an_empty_batch() {
    let r = rig("empty");
    assert_eq!(turn(&r), symbiotd::pipeline::PumpStats::default());
    assert_eq!(r.store.lock().unwrap().count().unwrap(), 0);
}

// ------------------------------------------ behaviour 7: publish after enrich

#[test]
fn subscribers_receive_the_enriched_event_not_the_raw_one() {
    let r = rig("enriched");
    let set = Arc::new(Mutex::new(SubscriptionSet::default()));
    let id = set.lock().unwrap().add(Filter::All).expect("subscribe");
    r.live.lock().unwrap().push(set.clone());

    assert!(r.queue.emit("process", "start", a_process_event(7)));
    let st = turn(&r);
    assert_eq!(st.published, 1);

    let batches = set.lock().unwrap().batches();
    let (sid, items, dropped) = batches.into_iter().next().expect("one batch");
    assert_eq!(sid, id);
    assert_eq!(dropped, 0);
    assert_eq!(items.len(), 1);

    // The envelope is what "after enrichment" means. A raw event has none of
    // these, and the App orders the stream by sequence.
    let e = &items[0];
    assert!(
        e["event"]["sequence"].as_u64().is_some(),
        "no sequence: {e}"
    );
    assert!(e["event"]["id"].as_str().is_some(), "no id: {e}");
    assert!(e["@timestamp"].as_str().is_some(), "no timestamp: {e}");
    assert_eq!(e["process"]["pid"], 7, "the payload must survive: {e}");
}

#[test]
fn what_a_subscriber_sees_is_also_in_the_store() {
    // The two views must agree. If publishing ran before the write, a
    // subscriber could hold an event `events.query` never returns.
    let r = rig("agree");
    let set = Arc::new(Mutex::new(SubscriptionSet::default()));
    set.lock().unwrap().add(Filter::All).expect("subscribe");
    r.live.lock().unwrap().push(set.clone());

    for pid in 1..=5 {
        r.queue.emit("process", "start", a_process_event(pid));
    }
    turn(&r);

    let published: Vec<u64> = set
        .lock()
        .unwrap()
        .batches()
        .into_iter()
        .flat_map(|(_, items, _)| items)
        .filter_map(|e| e["event"]["sequence"].as_u64())
        .collect();
    let stored: Vec<u64> = r
        .store
        .lock()
        .unwrap()
        .query(1000, 0)
        .expect("query")
        .iter()
        .filter_map(|e| e["event"]["sequence"].as_u64())
        .collect();

    assert_eq!(published.len(), 5);
    for seq in &published {
        assert!(
            stored.contains(seq),
            "sequence {seq} reached a subscriber but is not in the store"
        );
    }
}

#[test]
fn a_rejected_event_is_neither_stored_nor_published() {
    let r = rig("rejected");
    let set = Arc::new(Mutex::new(SubscriptionSet::default()));
    set.lock().unwrap().add(Filter::All).expect("subscribe");
    r.live.lock().unwrap().push(set.clone());

    // An unknown category/type pair, which the normalizer refuses rather than
    // coercing. It must not reach either destination.
    // Complete except for the category/type pair, so the refusal is about
    // behaviour 3 and not about a missing field.
    r.queue.emit(
        "process",
        "start",
        json!({
            "@timestamp": "2026-10-06T00:00:00Z",
            "event": {"kind": "event", "category": "nonsense", "type": "nope",
                      "action": "test", "module": "test"},
        }),
    );
    let st = turn(&r);
    assert_eq!(st.drained, 1);
    assert_eq!(st.rejected, 1);
    assert_eq!(st.stored, 0);
    assert_eq!(st.published, 0);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), 0);
    assert!(set.lock().unwrap().batches().is_empty());
}

#[test]
fn a_filtered_subscription_only_receives_what_it_asked_for() {
    let r = rig("filtered");
    let set = Arc::new(Mutex::new(SubscriptionSet::default()));
    set.lock()
        .unwrap()
        .add(Filter::Categories(vec!["network".into()]))
        .expect("subscribe");
    r.live.lock().unwrap().push(set.clone());

    r.queue.emit("process", "start", a_process_event(1));
    let st = turn(&r);
    assert_eq!(st.stored, 1, "it is still stored");
    assert_eq!(st.published, 0, "but it matches no subscription");
    assert!(set.lock().unwrap().batches().is_empty());
}

#[test]
fn pipeline_stage_loss_is_attributable_under_bounded_queue_load() {
    let r = rig_with_config(
        "loss-attribution",
        QueueConfig {
            capacity: 10,
            rate_limit_eps: 100_000,
            burst: 100_000,
        },
    );
    let mut invalid = a_process_event(1);
    invalid.as_object_mut().unwrap().remove("@timestamp");
    assert!(r.queue.emit("process", "start", invalid));
    let mut file_admitted = 0;
    for index in 0..500 {
        let file = json!({"@timestamp":"2026-10-06T00:00:00Z","event":{"kind":"event","category":"file","type":"access","action":"open","outcome":"success","module":"test"},"file":{"path":format!("/tmp/item-{index}")}});
        if r.queue.emit("file", "access", file) {
            file_admitted += 1;
        }
    }
    assert_eq!(file_admitted, 9);
    assert!(r.queue.emit("process", "start", a_process_event(999)));
    let drops = r.queue.drops();
    assert_eq!(drops.total, 492);
    assert_eq!(drops.by_category.get("file"), Some(&492));

    let health = symbiotd::health::Health::new("test");
    health.record_drops(drops.total);
    health.set_queue_depth(r.queue.len() as u64);
    let stats = pump(
        &r.queue,
        &r.normalizer,
        &r.store,
        &r.live,
        Some(&health),
        "2026-10-06T00:00:00Z",
        None,
    );
    health.set_queue_depth(r.queue.len() as u64);
    assert_eq!(stats.drained, 10);
    assert_eq!(stats.rejected, 1);
    assert_eq!(stats.normalized, 9);
    assert_eq!(stats.stored, 9);
    let status = health.status();
    assert_eq!(
        status["dropped"], 492,
        "file queue drops remain separate from normalization rejections"
    );
    assert_eq!(
        status["pipeline"]["unit"],
        "events except subscriber_offers (deliveries) and store_failed_batches (batches)"
    );
    assert_eq!(status["pipeline"]["counts"]["queue_drained"], 10);
    assert_eq!(status["pipeline"]["counts"]["normalized"], 9);
    assert_eq!(status["pipeline"]["counts"]["rejected"], 1);
    assert_eq!(status["pipeline"]["counts"]["persisted"], 9);
    assert_eq!(status["pipeline"]["counts"]["subscriber_offers"], 0);
    assert_eq!(status["pipeline"]["queue_depth"], 0);
    assert_eq!(r.store.lock().unwrap().count().unwrap(), 9);
}

#[test]
fn health_counts_each_completed_pipeline_stage_without_calling_offers_delivered() {
    let r = rig("stage-metrics");
    assert!(r.queue.emit("process", "start", a_process_event(42)));
    let health = symbiotd::health::Health::new("test");
    let stats = pump(
        &r.queue,
        &r.normalizer,
        &r.store,
        &r.live,
        Some(&health),
        "2026-10-06T00:00:00Z",
        None,
    );
    assert_eq!(stats.drained, 1);
    let status = health.status();
    assert_eq!(
        status["pipeline"]["unit"]
            .as_str()
            .unwrap()
            .contains("deliveries"),
        true
    );
    assert_eq!(status["pipeline"]["counts"]["queue_drained"], 1);
    assert_eq!(status["pipeline"]["counts"]["normalized"], 1);
    assert_eq!(status["pipeline"]["counts"]["persisted"], 1);
    assert_eq!(status["pipeline"]["counts"]["subscriber_offers"], 0);
    assert_eq!(status["pipeline"]["queue_depth"], 0);
}
