//! Health and metrics — `03-agent/01-runtime/health-and-metrics`, behaviours
//! 1, 2, 4 and 5 (3 is the `system.push` the socket server sends).

use serde_json::{json, Value};
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Behaviour 4: CPU and RSS are sampled every 5 s from `/proc/self`.
pub const SAMPLE_INTERVAL: Duration = Duration::from_secs(5);
/// Behaviour 5: over 10% of one core for 60 s emits an `agent/error`.
pub const CPU_BUDGET_PCT: f64 = 10.0;
pub const CPU_BUDGET_WINDOW: Duration = Duration::from_secs(60);

/// Read a `/proc` file with a BOUNDED read.
///
/// `fs::read_to_string` would work here because procfs files do end — but the
/// same call on `/dev/urandom` does not, and it cost this project two machine
/// reboots. Bounding every read under `/proc`, `/sys` and `/dev` removes the
/// judgement call rather than relying on remembering which paths are safe.
fn read_proc(path: &str, limit: u64) -> std::io::Result<String> {
    let f = std::fs::File::open(path)?;
    let mut s = String::new();
    f.take(limit).read_to_string(&mut s)?;
    Ok(s)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptureState {
    Capturing,
    Paused,
}

impl CaptureState {
    pub fn as_str(self) -> &'static str {
        match self {
            CaptureState::Capturing => "capturing",
            CaptureState::Paused => "paused",
        }
    }
}

/// A latency histogram reduced to what behaviour 1 reports: a p50 per
/// capability. Kept as a running reservoir rather than every sample, because
/// the Agent must not grow memory in proportion to events seen.
#[derive(Default)]
struct Latencies {
    samples: Vec<u64>,
}

impl Latencies {
    const CAP: usize = 1024;

    fn record(&mut self, us: u64) {
        if self.samples.len() < Self::CAP {
            self.samples.push(us);
        } else {
            // Replace a deterministic slot, so the window keeps moving without
            // an allocation and without unbounded growth.
            let i = (us as usize) % Self::CAP;
            self.samples[i] = us;
        }
    }

    fn p50(&self) -> u64 {
        if self.samples.is_empty() {
            return 0;
        }
        let mut v = self.samples.clone();
        v.sort_unstable();
        v[v.len() / 2]
    }
}

struct Inner {
    net: Latencies,
    proc_: Latencies,
    file: Latencies,
    dns: Latencies,
    /// (instant, count) pairs, trimmed to the last 5 minutes.
    drops: Vec<(Instant, u64)>,
    events: Vec<Instant>,
    cpu_pct: f64,
    rss_mb: f64,
    last_sample: Option<(Instant, f64)>,
    over_budget_since: Option<Instant>,
    modules: Vec<Value>,
    /// performance-budget behaviour 6.
    source_metrics: Value,
    /// Cumulative pump-stage counts; delivery counts are subscriber offers, not confirmed reads.
    pipeline_counts: std::collections::BTreeMap<&'static str, u64>,
    last_queue_dropped: u64,
    queue_dropped_by_category: std::collections::BTreeMap<String, u64>,
}

pub struct Health {
    /// Shared with `EventQueue`, so there is exactly ONE pause flag.
    paused: Arc<AtomicBool>,
    /// Bumped on every capture-state change, so a connection can tell it has
    /// not yet told its client (health-and-metrics behaviour 3).
    ///
    /// A counter rather than a flag: a flag that one connection clears is a
    /// notification the others never get, and two state changes inside one
    /// push interval would collapse into one with a flag.
    state_epoch: AtomicU64,
    kill_switch: AtomicBool,
    version: String,
    inner: Mutex<Inner>,
    queue_depth: AtomicU64,
}

impl Health {
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            paused: Arc::new(AtomicBool::new(false)),
            state_epoch: AtomicU64::new(0),
            kill_switch: AtomicBool::new(false),
            version: version.into(),
            queue_depth: AtomicU64::new(0),
            inner: Mutex::new(Inner {
                net: Latencies::default(),
                proc_: Latencies::default(),
                file: Latencies::default(),
                dns: Latencies::default(),
                drops: Vec::new(),
                events: Vec::new(),
                cpu_pct: 0.0,
                rss_mb: 0.0,
                last_sample: None,
                over_budget_since: None,
                modules: Vec::new(),
                source_metrics: crate::budget::Budgets::new(Instant::now()).metrics(),
                pipeline_counts: std::collections::BTreeMap::new(),
                last_queue_dropped: 0,
                queue_dropped_by_category: std::collections::BTreeMap::new(),
            }),
        }
    }

    /// Behaviour 2: `capture.pause` / `capture.resume`. The probes stay
    /// attached; only emission stops — which is why this is a flag here and not
    /// a teardown anywhere.
    /// There is ONE flag, shared with `EventQueue` through
    /// `share_paused_flag`. It used to be two — one here for reporting and
    /// one in the queue for discarding — with nothing linking them, so the
    /// Agent could report `capturing` while discarding every event, or
    /// report `paused` while still emitting. Two flags that must agree will
    /// eventually disagree; one flag cannot.
    pub fn set_paused(&self, paused: bool) {
        let was = self.paused.swap(paused, Ordering::Relaxed);
        // Only a real change bumps the epoch. Re-pausing an already-paused
        // Agent would otherwise push a notification saying nothing changed,
        // and a client that reconnects and re-asserts its view would make
        // every other client redraw.
        if was != paused {
            self.state_epoch.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Whether capture is paused right now.
    ///
    /// `set_paused` already returns nothing and swallows the previous value,
    /// so a caller that needs to know whether its own call CHANGED anything
    /// has to read first. `capture.pause` does, because pressing pause twice
    /// should not report success twice.
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    /// The current state epoch. A connection compares this with the one it
    /// last sent and pushes when they differ.
    /// Hand the ONE pause flag to the queue. Called once at startup; after
    /// that `set_paused` on either side moves the same cell.
    pub fn share_paused_flag(&self) -> Arc<AtomicBool> {
        self.paused.clone()
    }

    pub fn state_epoch(&self) -> u64 {
        self.state_epoch.load(Ordering::Relaxed)
    }

    pub fn state(&self) -> CaptureState {
        if self.paused.load(Ordering::Relaxed) {
            CaptureState::Paused
        } else {
            CaptureState::Capturing
        }
    }

    pub fn set_kill_switch(&self, engaged: bool) {
        self.kill_switch.store(engaged, Ordering::Relaxed);
    }

    /// performance-budget behaviour 6: `Budgets::metrics()` goes here so
    /// `system.status` reports drops PER SOURCE, not just a total. A total
    /// cannot tell a flood of file events from losing process execs.
    pub fn set_source_metrics(&self, m: Value) {
        self.inner.lock().expect("health").source_metrics = m;
    }

    pub fn set_queue_depth(&self, depth: u64) {
        self.queue_depth.store(depth, Ordering::Relaxed);
    }

    /// Observe monotonic queue totals. Only the new loss delta enters the
    /// five-minute drop window; repeated status updates must not count the
    /// same shedding interval again.
    pub fn observe_queue_totals(
        &self, admitted: u64, dropped: u64,
        by_category: std::collections::BTreeMap<String, u64>,
    ) {
        let mut g = self.inner.lock().expect("health");
        g.pipeline_counts.insert("queue_admitted", admitted);
        g.pipeline_counts.insert("queue_dropped", dropped);
        g.queue_dropped_by_category = by_category;
        let delta = dropped.saturating_sub(g.last_queue_dropped);
        g.last_queue_dropped = dropped;
        if delta > 0 {
            let now = Instant::now();
            g.drops.push((now, delta));
            g.drops.retain(|(at, _)| now.duration_since(*at) < Duration::from_secs(300));
        }
    }

    /// Add one completed pump turn. These counters are lifetime totals since Agent start.
    pub fn record_pipeline_turn(&self, stats: &crate::pipeline::PumpStats) {
        let mut g = self.inner.lock().expect("health");
        for (name, n) in [("queue_drained", stats.drained), ("normalized", stats.normalized),
            ("rejected", stats.rejected), ("persisted", stats.stored),
            ("subscriber_offers", stats.published)] {
            *g.pipeline_counts.entry(name).or_default() += n as u64;
        }
        if stats.store_error.is_some() {
            *g.pipeline_counts.entry("store_failed_batches").or_default() += 1;
        }
    }

    /// Update one source without replacing the health of other modules.
    pub fn update_module(&self, module: Value) {
        let mut g = self.inner.lock().expect("health");
        if let Some(existing) = g.modules.iter_mut().find(|m|m["id"]==module["id"]) {
            *existing=module;
        } else {g.modules.push(module);}
    }

    pub fn set_modules(&self, modules: Vec<Value>) {
        self.inner.lock().expect("health").modules = modules;
    }

    pub fn record_latency(&self, capability: &str, us: u64) {
        let mut g = self.inner.lock().expect("health");
        match capability {
            "net" => g.net.record(us),
            "proc" => g.proc_.record(us),
            "file" => g.file.record(us),
            "dns" => g.dns.record(us),
            _ => {}
        }
    }

    pub fn record_event(&self) {
        let mut g = self.inner.lock().expect("health");
        let now = Instant::now();
        g.events.push(now);
        // Keep only the last 5 s for the events/s figure.
        g.events.retain(|t| now.duration_since(*t) < Duration::from_secs(5));
    }

    pub fn record_drops(&self, n: u64) {
        if n == 0 {
            return;
        }
        let mut g = self.inner.lock().expect("health");
        let now = Instant::now();
        g.drops.push((now, n));
        g.drops.retain(|(t, _)| now.duration_since(*t) < Duration::from_secs(300));
    }

    /// Behaviour 4: sample CPU and RSS from `/proc/self`. Call every 5 s.
    ///
    /// CPU is a RATE, so it needs two samples; the first call establishes the
    /// baseline and reports 0 rather than a meaningless number computed against
    /// process start.
    pub fn sample_proc(&self) {
        let stat = match read_proc("/proc/self/stat", 8192) {
            Ok(s) => s,
            Err(_) => return,
        };
        // utime and stime are fields 14 and 15, after the comm field which may
        // itself contain spaces — so split after the closing parenthesis.
        let after = match stat.rfind(") ") {
            Some(i) => &stat[i + 2..],
            None => return,
        };
        let f: Vec<&str> = after.split_whitespace().collect();
        let ticks: f64 = match (f.get(11), f.get(12)) {
            (Some(u), Some(s)) => {
                u.parse::<f64>().unwrap_or(0.0) + s.parse::<f64>().unwrap_or(0.0)
            }
            _ => return,
        };
        // _SC_CLK_TCK is 100 on every Linux this targets.
        let secs = ticks / 100.0;

        let rss_mb = read_proc("/proc/self/statm", 1024)
            .ok()
            .and_then(|s| {
                s.split_whitespace().nth(1).and_then(|p| p.parse::<f64>().ok())
            })
            .map(|pages| pages * 4096.0 / 1_048_576.0)
            .unwrap_or(0.0);

        let now = Instant::now();
        let mut g = self.inner.lock().expect("health");
        g.rss_mb = rss_mb;
        if let Some((prev_t, prev_secs)) = g.last_sample {
            let wall = now.duration_since(prev_t).as_secs_f64();
            if wall > 0.0 {
                g.cpu_pct = ((secs - prev_secs) / wall) * 100.0;
            }
        }
        g.last_sample = Some((now, secs));

        // Behaviour 5: over budget for a full 60 s, not merely at one sample.
        if g.cpu_pct > CPU_BUDGET_PCT {
            g.over_budget_since.get_or_insert(now);
        } else {
            g.over_budget_since = None;
        }
    }

    /// Behaviour 5: returns the `agent/error` event when the budget has been
    /// exceeded for the whole window, and arms it again only after recovery.
    ///
    /// `now` is passed in, like the throttles in `destinations` and `rollup`,
    /// so the 60-second window can be exercised without a test that takes a
    /// minute — and so the positive case is tested at all, not just the
    /// "60 s has not elapsed" refusal.
    pub fn over_budget_event(&self, now: Instant) -> Option<Value> {
        let mut g = self.inner.lock().expect("health");
        let since = g.over_budget_since?;
        if now.duration_since(since) < CPU_BUDGET_WINDOW {
            return None;
        }
        let pct = g.cpu_pct;
        g.over_budget_since = None;
        Some(json!({
            "event": {"kind": "event", "category": "agent", "type": "error",
                      "action": "over_budget", "module": "runtime"},
            "symbiot": {"tags": ["over_budget"]},
            "error": {"cpu_pct": pct, "budget_pct": CPU_BUDGET_PCT,
                      "window_s": CPU_BUDGET_WINDOW.as_secs()}
        }))
    }

    /// Behaviour 1: the full `system.status` payload.
    pub fn status(&self) -> Value {
        let g = self.inner.lock().expect("health");
        let drops_5m: u64 = g.drops.iter().map(|(_, n)| n).sum();
        let eps = g.events.len() as f64 / 5.0;
        json!({
            "capture": self.state().as_str(),
            "latency": {
                "net_ms": g.net.p50() / 1000,
                "proc_ms": g.proc_.p50() / 1000,
                "p50_us": {"net": g.net.p50(), "proc": g.proc_.p50(),
                           "file": g.file.p50(), "dns": g.dns.p50()},
            },
            "events_per_sec": eps,
            "dropped": drops_5m,
            // performance-budget behaviour 6: per-source drop counts.
            "capture_sources": g.source_metrics,
            "pipeline": {"unit": "events except subscriber_offers (deliveries) and store_failed_batches (batches)",
                         "since": "agent_start", "counts": g.pipeline_counts,
                         "queue_dropped_by_category": g.queue_dropped_by_category,
                         "queue_depth": self.queue_depth.load(Ordering::Relaxed)},
            "drops_last_5m": drops_5m,
            "queue_depth": self.queue_depth.load(Ordering::Relaxed),
            "cpu_pct": g.cpu_pct,
            "rss_mb": g.rss_mb,
            "modules": g.modules,
            "kill_switch": if self.kill_switch.load(Ordering::Relaxed) { "engaged" } else { "off" },
            "active_profile": "routine-maintenance",
            "version": self.version,
            "remote_operator_enabled": false,
            "cloud_sources_enabled": false,
            "deep_inspection": {"enabled": false, "apps": 0},
            "route_probes_enabled": false,
        })
    }
}
