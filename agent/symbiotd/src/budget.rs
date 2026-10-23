//! Per-source capture budgets — `03-agent/02-capture-core/performance-budget`.
//!
//! The spec puts the token bucket in BPF, per CPU. This is the userspace
//! mirror: the same limits, the same shedding order and the same counters,
//! so the policy is defined and tested in one place and the BPF side can be
//! generated from it rather than drifting from it.
//!
//! ponytail: one bucket per source, not per CPU per source. A per-CPU array
//! only matters once the bucket itself is the contention point, which is a
//! kernel-side concern; split it when the BPF map lands.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::time::Instant;

/// The five capture sources the spec names limits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Process,
    Network,
    Dns,
    Syscall,
    File,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Process => "process",
            Source::Network => "network",
            Source::Dns => "dns",
            Source::Syscall => "syscall",
            Source::File => "file",
        }
    }

    pub fn parse(s: &str) -> Option<Source> {
        Some(match s {
            "process" => Source::Process,
            "network" => Source::Network,
            "dns" => Source::Dns,
            "syscall" => Source::Syscall,
            "file" => Source::File,
            _ => return None,
        })
    }

    /// The source an event's category belongs to, or None for anything that is
    /// not captured from the kernel (agent/*, action/*, metric, log).
    pub fn of_category(category: &str, etype: &str) -> Option<Source> {
        Some(match (category, etype) {
            ("process", _) => Source::Process,
            ("dns", _) => Source::Dns,
            ("network", _) => Source::Network,
            ("syscall", _) => Source::Syscall,
            ("file", _) => Source::File,
            _ => return None,
        })
    }

    /// Behaviour 2's defaults.
    pub fn default_eps(self) -> u64 {
        match self {
            Source::Process => 5_000,
            Source::Network => 5_000,
            Source::Dns => 2_000,
            Source::Syscall => 2_000,
            Source::File => 3_000,
        }
    }

    /// The config key, so `capture.limits.<source>_eps` is spelled in one place.
    pub fn config_key(self) -> String {
        format!("{}_eps", self.as_str())
    }
}

pub const ALL_SOURCES: [Source; 5] = [
    Source::Process,
    Source::Network,
    Source::Dns,
    Source::Syscall,
    Source::File,
];

/// Behaviour 3: file → syscall → dns → network → process. Process is shed
/// LAST because an exec is the event every other answer is reconstructed from.
pub const SHED_ORDER: [Source; 5] = [
    Source::File,
    Source::Syscall,
    Source::Dns,
    Source::Network,
    Source::Process,
];

/// `capture.limits` bounds from the config table.
pub const EPS_MIN: u64 = 100;
pub const EPS_MAX: u64 = 100_000;

struct Bucket {
    eps: u64,
    tokens: f64,
    last: Instant,
    dropped: u64,
    admitted: u64,
}

pub struct Budgets {
    buckets: BTreeMap<&'static str, Bucket>,
}

impl Budgets {
    /// Every source at its default limit.
    pub fn new(now: Instant) -> Self {
        let mut buckets = BTreeMap::new();
        for s in ALL_SOURCES {
            buckets.insert(
                s.as_str(),
                Bucket {
                    eps: s.default_eps(),
                    // Start full: an Agent that begins by shedding its first
                    // second of events would lose the boot burst, which is the
                    // most interesting second on the machine.
                    tokens: s.default_eps() as f64,
                    last: now,
                    dropped: 0,
                    admitted: 0,
                },
            );
        }
        Self { buckets }
    }

    /// Set one source's limit, clamped to the config table's 100..100000.
    /// Out-of-range is CLAMPED rather than ignored: a config saying 10 should
    /// become the minimum, not silently leave the default in place.
    pub fn set_eps(&mut self, s: Source, eps: u64) -> u64 {
        let eps = eps.clamp(EPS_MIN, EPS_MAX);
        if let Some(b) = self.buckets.get_mut(s.as_str()) {
            b.eps = eps;
            b.tokens = b.tokens.min(eps as f64);
        }
        eps
    }

    pub fn eps(&self, s: Source) -> u64 {
        self.buckets.get(s.as_str()).map_or(0, |b| b.eps)
    }

    /// Behaviour 1: one token per event, refilled by elapsed time, capped at
    /// one second's worth. Over the limit is counted and dropped.
    pub fn allow(&mut self, s: Source, now: Instant) -> bool {
        let Some(b) = self.buckets.get_mut(s.as_str()) else {
            return true;
        };
        let dt = now.saturating_duration_since(b.last).as_secs_f64();
        if dt > 0.0 {
            b.tokens = (b.tokens + dt * b.eps as f64).min(b.eps as f64);
            b.last = now;
        }
        if b.tokens >= 1.0 {
            b.tokens -= 1.0;
            b.admitted += 1;
            true
        } else {
            b.dropped += 1;
            false
        }
    }

    pub fn dropped(&self, s: Source) -> u64 {
        self.buckets.get(s.as_str()).map_or(0, |b| b.dropped)
    }

    pub fn admitted(&self, s: Source) -> u64 {
        self.buckets.get(s.as_str()).map_or(0, |b| b.admitted)
    }

    /// Behaviour 3: the next source to shed from among those still running.
    /// Returns None when the only thing left is nothing — never a source
    /// outside the set it was given.
    pub fn next_to_shed(active: &[Source]) -> Option<Source> {
        SHED_ORDER.iter().copied().find(|s| active.contains(s))
    }

    /// Behaviour 6: per-source drop counts for `system.status`.
    pub fn metrics(&self) -> Value {
        let mut m = serde_json::Map::new();
        for s in ALL_SOURCES {
            m.insert(
                s.as_str().to_string(),
                json!({"eps_limit": self.eps(s),
                       "dropped": self.dropped(s),
                       "admitted": self.admitted(s)}),
            );
        }
        Value::Object(m)
    }
}
