//! Event subscriptions — `03-agent/12-tool-api/event-subscriptions`,
//! behaviours 1, 2, 3 and 6 (4 is `system.push`, in health; 5 is the store's
//! `after_sequence` query, already in store.rs).

use serde_json::Value;
use std::collections::VecDeque;

/// Behaviour 1: batched up to 200 items or 100 ms.
pub const BATCH_MAX: usize = 200;
pub const BATCH_MS: u64 = 100;
/// Behaviour 2: each subscription buffers at most 5,000 items.
pub const BUFFER_MAX: usize = 5_000;
/// Behaviour 3: at most 16 subscriptions per client.
pub const MAX_PER_CLIENT: usize = 16;

/// A compiled filter. `rule-format.md` §3 conditions are a later increment, so
/// increment 0 supports the two shapes its screens need and REFUSES anything
/// else, rather than silently matching everything — a filter that quietly
/// matches more than it was asked to is a privacy problem, not a bug.
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    All,
    /// `{"category": "process"}` or `{"category": ["process", "network"]}`
    Categories(Vec<String>),
}

impl Filter {
    /// Behaviour 1: "compiles the condition once".
    pub fn compile(where_: &Value) -> Result<Self, String> {
        if where_.is_null() {
            return Ok(Filter::All);
        }
        let obj = match where_.as_object() {
            Some(o) if o.is_empty() => return Ok(Filter::All),
            Some(o) => o,
            None => return Err("where must be an object".into()),
        };
        let unknown: Vec<&String> = obj.keys().filter(|k| *k != "category").collect();
        if !unknown.is_empty() {
            return Err(format!(
                "this Agent supports only {{\"category\": ...}} filters in increment 0; \
                 unsupported: {unknown:?}"
            ));
        }
        let cats = match &obj["category"] {
            Value::String(s) => vec![s.clone()],
            Value::Array(a) => {
                let mut v = Vec::with_capacity(a.len());
                for x in a {
                    match x.as_str() {
                        Some(s) => v.push(s.to_string()),
                        None => return Err("category list must contain strings".into()),
                    }
                }
                v
            }
            _ => return Err("category must be a string or a list of strings".into()),
        };
        if cats.is_empty() {
            return Err("an empty category list would match nothing".into());
        }
        Ok(Filter::Categories(cats))
    }

    pub fn matches(&self, event: &Value) -> bool {
        match self {
            Filter::All => true,
            Filter::Categories(cats) => event["event"]["category"]
                .as_str()
                .map_or(false, |c| cats.iter().any(|w| w == c)),
        }
    }
}

/// One subscription's buffer.
pub struct Subscription {
    pub id: String,
    pub filter: Filter,
    buf: VecDeque<Value>,
    /// Behaviour 2: reported on the next push, then cleared, so each push says
    /// what was lost since the previous one rather than ever since connect.
    dropped: u64,
}

impl Subscription {
    pub fn new(id: impl Into<String>, filter: Filter) -> Self {
        Self { id: id.into(), filter, buf: VecDeque::new(), dropped: 0 }
    }

    pub fn len(&self) -> usize {
        self.buf.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }

    pub fn pending_dropped(&self) -> u64 {
        self.dropped
    }

    /// Offer an event. Returns true if it matched and was buffered.
    pub fn offer(&mut self, event: &Value) -> bool {
        if !self.filter.matches(event) {
            return false;
        }
        // Behaviour 2: overflow drops the OLDEST. A live stream's value is in
        // what just happened, so discarding the newest to preserve history
        // would be the wrong way round for this view.
        if self.buf.len() >= BUFFER_MAX {
            self.buf.pop_front();
            self.dropped += 1;
        }
        self.buf.push_back(event.clone());
        true
    }

    /// Take up to `BATCH_MAX` items for a push, with the dropped count that
    /// should accompany them.
    pub fn take_batch(&mut self) -> Option<(Vec<Value>, u64)> {
        if self.buf.is_empty() {
            return None;
        }
        let n = self.buf.len().min(BATCH_MAX);
        let items: Vec<Value> = self.buf.drain(..n).collect();
        let dropped = self.dropped;
        self.dropped = 0;
        Some((items, dropped))
    }
}

/// All subscriptions held by one connection.
#[derive(Default)]
pub struct SubscriptionSet {
    subs: Vec<Subscription>,
    next: u64,
}

impl SubscriptionSet {
    pub fn len(&self) -> usize {
        self.subs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.subs.is_empty()
    }

    /// Behaviour 3: at most 16 per client.
    pub fn add(&mut self, filter: Filter) -> Result<String, String> {
        if self.subs.len() >= MAX_PER_CLIENT {
            return Err(format!(
                "a client may hold at most {MAX_PER_CLIENT} subscriptions"
            ));
        }
        self.next += 1;
        let id = format!("sub-{}", self.next);
        self.subs.push(Subscription::new(id.clone(), filter));
        Ok(id)
    }

    /// Behaviour 6: unsubscribe frees the buffer immediately rather than
    /// leaving it to a sweep.
    pub fn remove(&mut self, id: &str) -> bool {
        match self.subs.iter().position(|s| s.id == id) {
            Some(i) => {
                self.subs.remove(i);
                true
            }
            None => false,
        }
    }

    /// Behaviour 6: disconnect frees everything.
    pub fn clear(&mut self) {
        self.subs.clear();
    }

    /// Offer an event to every subscription; returns how many buffered it.
    pub fn offer(&mut self, event: &Value) -> usize {
        let mut matched = 0;
        for s in self.subs.iter_mut() {
            if s.offer(event) {
                matched += 1;
            }
        }
        matched
    }

    pub fn batches(&mut self) -> Vec<(String, Vec<Value>, u64)> {
        let mut out = Vec::new();
        for s in self.subs.iter_mut() {
            if let Some((items, dropped)) = s.take_batch() {
                out.push((s.id.clone(), items, dropped));
            }
        }
        out
    }

    pub fn get(&self, id: &str) -> Option<&Subscription> {
        self.subs.iter().find(|s| s.id == id)
    }
}
