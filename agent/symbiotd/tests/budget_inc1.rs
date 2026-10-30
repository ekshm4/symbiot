//! `03-agent/02-capture-core/performance-budget`.
//!
//! Four of the six increment-1 behaviours. `flood_recovery` (behaviour 4) and
//! `ci_budget_gate` (behaviour 5) are NOT here and are not quietly missing:
//! one needs the 50k events/s flood fixture under a real kernel and the other
//! is a CI job, both of which need the VM this machine cannot run probes in.

use std::time::{Duration, Instant};
use symbiotd::budget::*;
use symbiotd::health::Health;

// --------------------------------------------- 1. kernel_token_bucket

/// One token per event, refilled by elapsed time, and events over the limit
/// are COUNTED as well as dropped.
#[test]
fn kernel_token_bucket() {
    let t0 = Instant::now();
    let mut b = Budgets::new(t0);
    b.set_eps(Source::Dns, 100);

    // The bucket starts full, so the first 100 go through at one instant.
    for i in 0..100 {
        assert!(b.allow(Source::Dns, t0), "event {i} should be admitted");
    }
    assert_eq!(b.admitted(Source::Dns), 100);
    assert_eq!(b.dropped(Source::Dns), 0);

    // The 101st at the same instant is over the limit: dropped AND counted.
    assert!(!b.allow(Source::Dns, t0));
    assert_eq!(b.dropped(Source::Dns), 1, "a drop that is not counted is invisible");
    assert_eq!(b.admitted(Source::Dns), 100, "a dropped event is not admitted");

    // Half a second later, half a second's tokens are back — not all of them.
    let half = t0 + Duration::from_millis(500);
    let mut ok = 0;
    for _ in 0..100 {
        if b.allow(Source::Dns, half) {
            ok += 1;
        }
    }
    assert_eq!(ok, 50, "500 ms at 100/s refills 50 tokens, got {ok}");

    // The bucket is CAPPED at one second's worth: idling for an hour does not
    // buy an hour of burst, which is the whole point of a limit.
    let later = t0 + Duration::from_secs(3600);
    let mut ok = 0;
    for _ in 0..500 {
        if b.allow(Source::Dns, later) {
            ok += 1;
        }
    }
    assert_eq!(ok, 100, "the bucket caps at the per-second limit, got {ok}");

    // Each source has its OWN bucket: exhausting dns must not touch process.
    assert!(b.allow(Source::Process, t0), "process has its own tokens");
    assert_eq!(b.dropped(Source::Process), 0);
}

// ------------------------------------------------- 2. default_limits

/// Behaviour 2's numbers exactly, and the config path that overrides them.
#[test]
fn default_limits() {
    assert_eq!(Source::Process.default_eps(), 5_000);
    assert_eq!(Source::Network.default_eps(), 5_000);
    assert_eq!(Source::Dns.default_eps(), 2_000);
    assert_eq!(Source::Syscall.default_eps(), 2_000);
    assert_eq!(Source::File.default_eps(), 3_000);

    let mut b = Budgets::new(Instant::now());
    for s in ALL_SOURCES {
        assert_eq!(b.eps(s), s.default_eps(), "{} starts at its default", s.as_str());
    }

    // The config table's 100..100000. Out of range is CLAMPED, not ignored: a
    // config asking for 10 should become the minimum, not silently leave the
    // default in place while the operator believes they lowered it.
    assert_eq!(b.set_eps(Source::File, 10), EPS_MIN);
    assert_eq!(b.eps(Source::File), EPS_MIN);
    assert_eq!(b.set_eps(Source::File, 999_999), EPS_MAX);
    assert_eq!(b.eps(Source::File), EPS_MAX);
    assert_eq!(b.set_eps(Source::File, 4_000), 4_000, "an in-range value is kept");
    assert_eq!(b.eps(Source::File), 4_000);

    // Lowering the limit must lower the tokens in hand too, or the old
    // allowance would survive the change.
    let t0 = Instant::now();
    let mut b2 = Budgets::new(t0);
    b2.set_eps(Source::Dns, 100);
    let mut ok = 0;
    for _ in 0..2_000 {
        if b2.allow(Source::Dns, t0) {
            ok += 1;
        }
    }
    assert_eq!(ok, 100, "the new limit applies immediately, got {ok}");

    // The config key is spelled one way.
    assert_eq!(Source::Dns.config_key(), "dns_eps");
    assert_eq!(Source::parse("syscall"), Some(Source::Syscall));
    assert_eq!(Source::parse("nope"), None);

    // Categories map to sources; anything not captured from the kernel maps to
    // none, so an agent/error cannot be rate-limited as if it were traffic.
    assert_eq!(Source::of_category("network", "connection"), Some(Source::Network));
    assert_eq!(Source::of_category("dns", "query"), Some(Source::Dns));
    assert_eq!(Source::of_category("process", "start"), Some(Source::Process));
    assert_eq!(Source::of_category("agent", "error"), None);
    assert_eq!(Source::of_category("action", "run"), None);
    assert_eq!(Source::of_category("metric", "sample"), None);
}

// --------------------------------------------------- 3. shed_priority

/// file → syscall → dns → network → process, process last.
#[test]
fn shed_priority() {
    assert_eq!(
        SHED_ORDER,
        [Source::File, Source::Syscall, Source::Dns, Source::Network, Source::Process],
        "behaviour 3's order, verbatim"
    );

    // With everything running, file goes first.
    assert_eq!(Budgets::next_to_shed(&ALL_SOURCES), Some(Source::File));

    // Then the order holds as each is exhausted.
    let mut active: Vec<Source> = ALL_SOURCES.to_vec();
    let mut order = Vec::new();
    while let Some(s) = Budgets::next_to_shed(&active) {
        order.push(s);
        active.retain(|x| *x != s);
    }
    assert_eq!(order, SHED_ORDER.to_vec());

    // Process is shed LAST, which is the claim worth its own assertion: an
    // exec is the event every other answer is reconstructed from.
    assert_eq!(*SHED_ORDER.last().expect("order"), Source::Process);
    assert_eq!(Budgets::next_to_shed(&[Source::Process]), Some(Source::Process));
    assert_eq!(
        Budgets::next_to_shed(&[Source::Process, Source::Network]),
        Some(Source::Network),
        "network before process"
    );

    // Never a source outside the set it was given, and None for an empty set.
    assert_eq!(Budgets::next_to_shed(&[]), None);
    assert_eq!(Budgets::next_to_shed(&[Source::Dns]), Some(Source::Dns));
}

// -------------------------------------------------- 6. drops_in_status

/// Per-source drop counts reach `system.status`.
#[test]
fn drops_in_status() {
    let t0 = Instant::now();
    let mut b = Budgets::new(t0);
    b.set_eps(Source::Dns, 100);
    b.set_eps(Source::File, 100);

    for _ in 0..150 {
        b.allow(Source::Dns, t0);
    }
    for _ in 0..110 {
        b.allow(Source::File, t0);
    }

    let m = b.metrics();
    assert_eq!(m["dns"]["dropped"], 50, "{m}");
    assert_eq!(m["dns"]["admitted"], 100);
    assert_eq!(m["dns"]["eps_limit"], 100);
    assert_eq!(m["file"]["dropped"], 10, "{m}");
    assert_eq!(m["process"]["dropped"], 0, "an untouched source reports zero");
    assert_eq!(m["process"]["eps_limit"], 5_000);

    // Every source appears, even at zero: a missing key reads as "no data"
    // rather than "no drops", and those are different answers.
    for s in ALL_SOURCES {
        assert!(m.get(s.as_str()).is_some(), "{} missing from {m}", s.as_str());
    }

    // And it reaches status, PER SOURCE. A total cannot tell a flood of file
    // events from losing process execs.
    let h = Health::new("0.1.0");
    h.set_source_metrics(m.clone());
    let st = h.status();
    assert_eq!(st["capture_sources"]["dns"]["dropped"], 50, "{st}");
    assert_eq!(st["capture_sources"]["file"]["dropped"], 10);
    assert_ne!(
        st["capture_sources"]["dns"]["dropped"],
        st["capture_sources"]["file"]["dropped"],
        "the two sources must not be reported as one number"
    );

    // A fresh Health already carries every source at zero, so the field is
    // never absent while the Agent is still starting up.
    let fresh = Health::new("0.1.0").status();
    for s in ALL_SOURCES {
        assert_eq!(fresh["capture_sources"][s.as_str()]["dropped"], 0,
                   "{} should start at zero", s.as_str());
    }
}
