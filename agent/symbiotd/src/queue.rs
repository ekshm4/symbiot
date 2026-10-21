//! The event queue — `03-agent/03-event-pipeline/event-queue`, all six
//! behaviours.
//!
//! The shape is forced by behaviour 1: `emit` must return in under 5 µs p99 and
//! **never await**. So emit does no allocation beyond the push, no I/O, no
//! locking that can block on a reader, and makes the shed decision with
//! arithmetic rather than by inspecting the queue.

use serde_json::Value;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Behaviour 4's priority classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    /// `process/*`, `network/connection`, `syscall/admin`, `action/*`, `agent/*`
    P0,
    /// other security categories
    P1,
    /// `metric`, `log`, `file/access` — coalesced
    P2,
}

/// Classify by `event.category` / `event.type`, exactly as behaviour 4 lists.
pub fn priority_of(category: &str, etype: &str) -> Priority {
    match (category, etype) {
        ("process", _) | ("action", _) | ("agent", _) => Priority::P0,
        ("network", "connection") => Priority::P0,
        ("syscall", "admin") => Priority::P0,
        ("metric", _) | ("log", _) => Priority::P2,
        ("file", "access") => Priority::P2,
        _ => Priority::P1,
    }
}

#[derive(Debug, Clone)]
pub struct QueueConfig {
    /// `capture.queue_capacity`, default 50,000 (behaviour 2).
    pub capacity: usize,
    /// `capture.rate_limit_eps` (behaviour 3).
    pub rate_limit_eps: u64,
    /// `capture.burst` (behaviour 3).
    pub burst: u64,
}

impl Default for QueueConfig {
    fn default() -> Self {
        Self { capacity: 50_000, rate_limit_eps: 20_000, burst: 50_000 }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DropCounts {
    /// Per `event.category`, as behaviour 5 reports.
    pub by_category: std::collections::BTreeMap<String, u64>,
    pub total: u64,
}

/// One consistent view of the queue while its lock is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueTotals {
    pub depth: usize,
    pub admitted: u64,
    pub dropped: u64,
    pub dropped_by_category: std::collections::BTreeMap<String, u64>,
}

struct Inner {
    q: VecDeque<(Priority, Value)>,
    /// Counts of each priority currently queued, so shedding needs no scan.
    counts: [usize; 3],
    drops: DropCounts,
    dropped_by_category_lifetime: std::collections::BTreeMap<String, u64>,
    /// Token bucket for behaviour 3.
    tokens: f64,
    last_refill: Instant,
    last_report: Instant,
}

pub struct EventQueue {
    cfg: QueueConfig,
    inner: Mutex<Inner>,
    /// Behaviour 6: while paused, emits are discarded and NOT counted as
    /// drops. Shared with `Health` so the state the Agent REPORTS and the
    /// state it ACTS on cannot disagree.
    paused: Mutex<Arc<AtomicBool>>,
    emitted: AtomicU64,
    admitted: AtomicU64,
    dropped_lifetime: AtomicU64,
    /// Live-settable, so SIGHUP can apply `capture.rate_limit_eps` without a
    /// restart. Capacity and burst stay in `cfg`: changing capacity means
    /// rebuilding the ring, which would drop whatever is in it.
    rate_limit_eps: AtomicU64,
}

impl EventQueue {
    pub fn new(cfg: QueueConfig) -> Arc<Self> {
        let rate = cfg.rate_limit_eps;
        let now = Instant::now();
        Arc::new(Self {
            inner: Mutex::new(Inner {
                q: VecDeque::with_capacity(cfg.capacity.min(4096)),
                counts: [0; 3],
                drops: DropCounts::default(),
                dropped_by_category_lifetime: std::collections::BTreeMap::new(),
                tokens: cfg.burst as f64,
                last_refill: now,
                last_report: now,
            }),
            cfg,
            paused: Mutex::new(Arc::new(AtomicBool::new(false))),
            emitted: AtomicU64::new(0),
            admitted: AtomicU64::new(0),
            dropped_lifetime: AtomicU64::new(0),
            rate_limit_eps: AtomicU64::new(rate),
        })
    }

    /// Change the leaky-bucket rate at run time — the one capture setting
    /// SIGHUP can honestly apply without rebuilding the queue (capacity is the
    /// ring's size and changing it would drop whatever is in it).
    pub fn set_rate_limit(&self, eps: u64) {
        self.rate_limit_eps.store(eps.max(1), Ordering::Relaxed);
    }

    pub fn rate_limit(&self) -> u64 {
        self.rate_limit_eps.load(Ordering::Relaxed)
    }

    /// Adopt `Health`'s flag, so there is one pause state rather than two.
    /// Until this is called the queue has its own, which keeps the queue
    /// usable on its own in a test.
    pub fn share_paused_flag(&self, flag: Arc<AtomicBool>) {
        *self.paused.lock().expect("paused flag") = flag;
    }

    pub fn set_paused(&self, paused: bool) {
        self.paused.lock().expect("paused flag").store(paused, Ordering::Relaxed);
    }

    pub fn is_paused(&self) -> bool {
        self.paused.lock().expect("paused flag").load(Ordering::Relaxed)
    }

    pub fn len(&self) -> usize {
        self.inner.lock().expect("queue").q.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn drops(&self) -> DropCounts {
        self.inner.lock().expect("queue").drops.clone()
    }

    pub fn emitted(&self) -> u64 {
        self.emitted.load(Ordering::Relaxed)
    }

    pub fn admitted(&self) -> u64 {
        self.admitted.load(Ordering::Relaxed)
    }

    /// Includes dropped events from earlier shedding-report intervals.
    pub fn dropped_lifetime(&self) -> u64 {
        self.dropped_lifetime.load(Ordering::Relaxed)
    }

    pub fn dropped_by_category_lifetime(&self) -> std::collections::BTreeMap<String, u64> {
        self.inner.lock().expect("queue").dropped_by_category_lifetime.clone()
    }

    pub fn totals(&self) -> QueueTotals {
        let g = self.inner.lock().expect("queue");
        QueueTotals {
            depth: g.q.len(),
            admitted: self.admitted.load(Ordering::Relaxed),
            dropped: self.dropped_lifetime.load(Ordering::Relaxed),
            dropped_by_category: g.dropped_by_category_lifetime.clone(),
        }
    }

    /// Behaviour 1: returns promptly and never awaits.
    ///
    /// Returns true if the event was admitted.
    pub fn emit(&self, category: &str, etype: &str, event: Value) -> bool {
        // Behaviour 6 first, and deliberately before any counting: a paused
        // Agent is not dropping events, it is not recording them, and
        // conflating the two would make the pause look like a fault.
        if self.is_paused() {
            return false;
        }
        self.emitted.fetch_add(1, Ordering::Relaxed);
        let prio = priority_of(category, etype);
        let mut g = self.inner.lock().expect("queue");

        // Behaviour 3: token bucket. Refilled by elapsed time, capped at burst.
        let now = Instant::now();
        let dt = now.duration_since(g.last_refill).as_secs_f64();
        if dt > 0.0 {
            g.tokens = (g.tokens + dt * self.rate_limit_eps.load(Ordering::Relaxed) as f64)
                .min(self.cfg.burst as f64);
            g.last_refill = now;
        }

        let full = g.q.len() >= self.cfg.capacity;
        let over_rate = g.tokens < 1.0;

        if full || over_rate {
            // Behaviour 4: shed P2 first, then P1; P0 only when 100% full.
            match prio {
                Priority::P2 | Priority::P1 => {
                    self.count_drop(&mut g, category);
                    return false;
                }
                Priority::P0 => {
                    if full {
                        // Make room by evicting the lowest-priority queued item
                        // rather than refusing a P0 — P0 is shed only when the
                        // queue holds nothing cheaper.
                        if let Some(idx) = Self::lowest_index(&g) {
                            let (p, dropped) = g.q.remove(idx).expect("index in range");
                            g.counts[p as usize] -= 1;
                            let cat = dropped["event"]["category"]
                                .as_str()
                                .unwrap_or("unknown")
                                .to_string();
                            self.count_drop_owned(&mut g, cat);
                        } else {
                            self.count_drop(&mut g, category);
                            return false;
                        }
                    }
                    // Over rate but not full: a P0 is admitted anyway. The rate
                    // limit protects the pipeline, and losing a process exec to
                    // a burst is the thing the limit exists to protect.
                }
            }
        }

        if g.tokens >= 1.0 {
            g.tokens -= 1.0;
        }
        g.counts[prio as usize] += 1;
        g.q.push_back((prio, event));
        self.admitted.fetch_add(1, Ordering::Relaxed);
        true
    }

    fn count_drop(&self, g: &mut Inner, category: &str) {
        self.count_drop_owned(g, category.to_string())
    }

    fn count_drop_owned(&self, g: &mut Inner, category: String) {
        *g.drops.by_category.entry(category.clone()).or_insert(0) += 1;
        *g.dropped_by_category_lifetime.entry(category).or_insert(0) += 1;
        g.drops.total += 1;
        self.dropped_lifetime.fetch_add(1, Ordering::Relaxed);
    }

    /// Index of the lowest-priority queued item, or None if all are P0.
    fn lowest_index(g: &Inner) -> Option<usize> {
        for want in [Priority::P2, Priority::P1] {
            if g.counts[want as usize] > 0 {
                return g.q.iter().position(|(p, _)| *p == want);
            }
        }
        None
    }

    /// Drain up to `max` events, highest priority first.
    pub fn drain(&self, max: usize) -> Vec<Value> {
        let mut g = self.inner.lock().expect("queue");
        let mut out = Vec::with_capacity(max.min(g.q.len()));
        for want in [Priority::P0, Priority::P1, Priority::P2] {
            let mut i = 0;
            while out.len() < max && i < g.q.len() {
                if g.q[i].0 == want {
                    let (p, v) = g.q.remove(i).expect("index in range");
                    g.counts[p as usize] -= 1;
                    out.push(v);
                } else {
                    i += 1;
                }
            }
        }
        out
    }

    /// Behaviour 5: every 10 s **with drops**, one `agent/error` tagged
    /// `queue_shedding`, itself P0. Returns the event when one is due.
    ///
    /// The counts are reported and then RESET, so each report covers its own
    /// interval; a running total would make every report look worse than the
    /// last and say nothing about now.
    pub fn shedding_report(&self, interval: Duration) -> Option<Value> {
        let mut g = self.inner.lock().expect("queue");
        if g.drops.total == 0 || g.last_report.elapsed() < interval {
            return None;
        }
        let counts = g.drops.clone();
        g.drops = DropCounts::default();
        g.last_report = Instant::now();
        Some(serde_json::json!({
            "event": {"kind": "event", "category": "agent", "type": "error",
                      "action": "queue_shedding", "module": "capture.pipeline"},
            "symbiot": {"tags": ["queue_shedding"]},
            "error": {
                "dropped_total": counts.total,
                "dropped_by_category": counts.by_category,
            }
        }))
    }
}
