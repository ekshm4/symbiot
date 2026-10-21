//! One turn of the event pipeline — `03-agent/03-event-pipeline/normalization`,
//! behaviours 6 and 7.
//!
//! This used to live inline in `bin/symbiotd.rs`, which meant the single most
//! important ordering in the Agent — normalize, store, THEN publish — had no
//! test at all. The order matters in both directions:
//!
//!   * publishing before storing would let a subscriber see an event that a
//!     later query cannot find, so the live view and the history disagree;
//!   * publishing a raw event would hand subscribers something with no
//!     sequence, no id and no envelope, which the App cannot place in order.

use crate::health::Health;
use crate::normalize::Normalizer;
use crate::queue::EventQueue;
use crate::store::EventStore;
use crate::subs::SubscriptionSet;
use serde_json::Value;
use std::sync::{Arc, Mutex};

/// Behaviour 6: at most 500 events per batch.
pub const BATCH_MAX: usize = 500;

#[derive(Debug, Default, PartialEq)]
pub struct PumpStats {
    /// Taken off the queue this turn.
    pub drained: usize,
    /// Survived normalization.
    pub normalized: usize,
    /// Refused by the normalizer, so neither stored nor published.
    pub rejected: usize,
    /// Written to the store.
    pub stored: usize,
    /// Offered to subscriptions, summed over all of them.
    pub published: usize,
    /// Set when the store refused the batch. Nothing is published in that
    /// case: a subscriber must never be told about an event the history does
    /// not have.
    pub store_error: Option<String>,
    /// Alerts raised this turn, newest-first order not guaranteed.
    ///
    /// Returned rather than published from here: `pump` owns the ORDER
    /// (normalize, store, publish) and the caller owns the alert store's
    /// lock. Reaching into that lock from inside the pump would nest two
    /// locks in an order nothing else uses.
    pub alerts: Vec<Value>,
}

/// What `pump` needs to run the rules. Absent means no detection — which is
/// what every caller that only cares about the event path passes.
pub struct Detection<'a> {
    pub rules: &'a crate::rules::RuleSet,
    pub lists: &'a std::collections::HashMap<String, Vec<String>>,
    pub alerts: &'a mut crate::alert::Alerts,
    pub agent_id: &'a str,
}

/// Drain, normalize, store, publish — in that order, once.
pub fn pump(
    queue: &EventQueue,
    normalizer: &Normalizer,
    store: &Mutex<EventStore>,
    live: &Mutex<Vec<Arc<Mutex<SubscriptionSet>>>>,
    health: Option<&Health>,
    now_rfc3339: &str,
    detect: Option<Detection<'_>>,
) -> PumpStats {
    let mut st = PumpStats::default();
    let raw = queue.drain(BATCH_MAX);
    st.drained = raw.len();
    if raw.is_empty() {
        if let Some(h) = health { h.record_pipeline_turn(&st); }
        return st;
    }

    let mut batch: Vec<Value> = Vec::with_capacity(raw.len());
    for r in raw {
        match normalizer.normalize(r, now_rfc3339) {
            Ok(e) => batch.push(e),
            // The normalizer counts rejects per module itself; this only
            // needs to know the event goes no further.
            Err(_) => st.rejected += 1,
        }
    }
    st.normalized = batch.len();
    if batch.is_empty() {
        if let Some(h) = health { h.record_pipeline_turn(&st); }
        return st;
    }

    // Store FIRST. If the write fails, publish nothing: a live subscriber
    // seeing an event that `events.query` cannot return is worse than a gap,
    // because it makes the history look like it lost something.
    if let Err(e) = store.lock().expect("store").insert_batch(&batch) {
        st.store_error = Some(e.to_string());
        if let Some(h) = health { h.record_pipeline_turn(&st); }
        return st;
    }
    st.stored = batch.len();

    // Behaviour 7: publish AFTER enrichment, so every subscriber gets the
    // normalized event with its envelope rather than the raw one.
    let sets = live.lock().expect("live").clone();
    for s in sets {
        let mut g = s.lock().expect("subs");
        for e in &batch {
            if g.offer(e) > 0 {
                st.published += 1;
            }
        }
    }

    // Detection runs AFTER the store write, for the same reason publishing
    // does: an alert pointing at an event the history does not have is an
    // alert a reader cannot check.
    if let Some(d) = detect {
        st.alerts = crate::alert::detect(
            d.alerts, d.rules, d.lists, &batch, d.agent_id, now_rfc3339,
        );
    }

    if let Some(h) = health {
        for _ in &batch {
            h.record_event();
        }
    }
    if let Some(h) = health { h.record_pipeline_turn(&st); }
    st
}
