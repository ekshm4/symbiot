//! event-queue, all six behaviours.

use serde_json::json;
use std::time::{Duration, Instant};
use symbiotd::queue::{priority_of, EventQueue, Priority, QueueConfig};

fn ev(cat: &str, ty: &str) -> serde_json::Value {
    json!({"event": {"category": cat, "type": ty, "kind": "event"}})
}

#[test]
fn emit_returns_in_under_5us_p99() {
    // Behaviour 1. Measured over 5 runs for the same reason the redactor's
    // budget is: one run of a microsecond-scale measurement is noise.
    let q = EventQueue::new(QueueConfig { capacity: 200_000, ..Default::default() });
    let mut p99s: Vec<f64> = Vec::new();
    for _ in 0..5 {
        let mut ns: Vec<u128> = Vec::with_capacity(20_000);
        for i in 0..20_000 {
            let e = ev("process", "start");
            let t = Instant::now();
            q.emit("process", "start", e);
            ns.push(t.elapsed().as_nanos() as u128);
            if i % 5000 == 0 {
                q.drain(5000);
            }
        }
        ns.sort_unstable();
        p99s.push(ns[(ns.len() as f64 * 0.99) as usize] as f64 / 1000.0);
    }
    p99s.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let med = p99s[2];
    println!("emit p99 over 5 runs: median {med:.2} us (min {:.2}, max {:.2})", p99s[0], p99s[4]);
    assert!(med < 5.0, "emit p99 median is {med:.2} us, over the 5 us budget");
}

#[test]
fn priority_classes_match_the_spec_list() {
    // Behaviour 4's list, verbatim.
    assert_eq!(priority_of("process", "start"), Priority::P0);
    assert_eq!(priority_of("process", "end"), Priority::P0);
    assert_eq!(priority_of("network", "connection"), Priority::P0);
    assert_eq!(priority_of("syscall", "admin"), Priority::P0);
    assert_eq!(priority_of("action", "start"), Priority::P0);
    assert_eq!(priority_of("agent", "error"), Priority::P0);
    // network types OTHER than connection are not P0.
    assert_eq!(priority_of("network", "denied"), Priority::P1);
    assert_eq!(priority_of("syscall", "info"), Priority::P1);
    assert_eq!(priority_of("dns", "protocol"), Priority::P1);
    assert_eq!(priority_of("metric", "info"), Priority::P2);
    assert_eq!(priority_of("log", "info"), Priority::P2);
    assert_eq!(priority_of("file", "access"), Priority::P2);
    // file types other than access are security-relevant.
    assert_eq!(priority_of("file", "change"), Priority::P1);
}

#[test]
fn the_queue_holds_at_most_its_capacity() {
    // Behaviour 2.
    let q = EventQueue::new(QueueConfig { capacity: 100, rate_limit_eps: 1_000_000,
                                          burst: 1_000_000 });
    for _ in 0..500 {
        q.emit("dns", "protocol", ev("dns", "protocol"));
    }
    assert_eq!(q.len(), 100);
    assert_eq!(q.drops().total, 400);
}

#[test]
fn shedding_drops_p2_first_then_p1_and_p0_only_when_full() {
    // Behaviour 4's shedding order.
    let cfg = QueueConfig { capacity: 3, rate_limit_eps: 1_000_000, burst: 1_000_000 };
    let q = EventQueue::new(cfg);
    assert!(q.emit("metric", "info", ev("metric", "info")));       // P2
    assert!(q.emit("dns", "protocol", ev("dns", "protocol")));     // P1
    assert!(q.emit("process", "start", ev("process", "start")));   // P0
    assert_eq!(q.len(), 3);

    // Full. A P2 is refused outright.
    assert!(!q.emit("log", "info", ev("log", "info")));
    // A P1 is refused too.
    assert!(!q.emit("dns", "protocol", ev("dns", "protocol")));
    // A P0 is admitted, evicting the cheapest thing queued — the P2.
    assert!(q.emit("process", "end", ev("process", "end")));
    assert_eq!(q.len(), 3);

    let drained = q.drain(10);
    let cats: Vec<&str> = drained.iter()
        .map(|e| e["event"]["category"].as_str().unwrap()).collect();
    // The metric was evicted; both process events survive.
    assert_eq!(cats.iter().filter(|c| **c == "process").count(), 2);
    assert!(!cats.contains(&"metric"), "the P2 should have been evicted: {cats:?}");
    assert!(cats.contains(&"dns"), "the P1 should have survived: {cats:?}");
}

#[test]
fn drain_returns_highest_priority_first() {
    let q = EventQueue::new(QueueConfig { capacity: 100, rate_limit_eps: 1_000_000,
                                          burst: 1_000_000 });
    q.emit("metric", "info", ev("metric", "info"));
    q.emit("dns", "protocol", ev("dns", "protocol"));
    q.emit("process", "start", ev("process", "start"));
    let cats: Vec<String> = q.drain(10).iter()
        .map(|e| e["event"]["category"].as_str().unwrap().to_string()).collect();
    assert_eq!(cats, vec!["process", "dns", "metric"]);
}

#[test]
fn sustained_intake_over_the_rate_limit_sheds_but_bursts_are_admitted() {
    // Behaviour 3. A burst up to `burst` is admitted; beyond the sustained
    // rate, low-priority events shed.
    let q = EventQueue::new(QueueConfig { capacity: 10_000, rate_limit_eps: 100, burst: 50 });
    let mut admitted = 0;
    for _ in 0..50 {
        if q.emit("dns", "protocol", ev("dns", "protocol")) { admitted += 1; }
    }
    assert_eq!(admitted, 50, "the whole burst should be admitted");
    // The bucket is now empty, so the next low-priority events shed even though
    // the queue is nowhere near full.
    let mut shed = 0;
    for _ in 0..20 {
        if !q.emit("dns", "protocol", ev("dns", "protocol")) { shed += 1; }
    }
    assert!(shed > 0, "sustained intake past the limit must shed");
    assert!(q.len() < 10_000, "and not by filling the queue");
}

#[test]
fn a_p0_is_admitted_over_the_rate_limit_while_there_is_room() {
    // Losing a process exec to a burst is the thing the limit exists to protect.
    let q = EventQueue::new(QueueConfig { capacity: 1000, rate_limit_eps: 1, burst: 1 });
    q.emit("process", "start", ev("process", "start"));     // uses the token
    assert!(!q.emit("metric", "info", ev("metric", "info")), "P2 sheds over rate");
    assert!(q.emit("process", "start", ev("process", "start")), "P0 is admitted");
}

#[test]
fn a_paused_agent_discards_without_counting_drops() {
    // Behaviour 6, and the distinction matters: a paused Agent is not dropping
    // events, it is not recording them. Counting them as drops would make a
    // deliberate pause look like a fault.
    let q = EventQueue::new(QueueConfig::default());
    q.set_paused(true);
    for _ in 0..100 {
        assert!(!q.emit("process", "start", ev("process", "start")));
    }
    assert_eq!(q.len(), 0);
    assert_eq!(q.drops().total, 0, "a pause is not a drop");
    assert_eq!(q.emitted(), 0, "and it is not an emit either");

    q.set_paused(false);
    assert!(q.emit("process", "start", ev("process", "start")));
    assert_eq!(q.len(), 1);
}

#[test]
fn shedding_is_reported_every_interval_when_there_are_drops() {
    // Behaviour 5.
    let q = EventQueue::new(QueueConfig { capacity: 1, rate_limit_eps: 1_000_000,
                                          burst: 1_000_000 });
    assert!(q.shedding_report(Duration::from_millis(0)).is_none(),
            "no drops means no report");

    q.emit("process", "start", ev("process", "start"));
    for _ in 0..5 { q.emit("metric", "info", ev("metric", "info")); }
    for _ in 0..3 { q.emit("dns", "protocol", ev("dns", "protocol")); }

    let r = q.shedding_report(Duration::from_millis(0)).expect("a report is due");
    assert_eq!(r["event"]["category"], "agent");
    assert_eq!(r["event"]["type"], "error");
    assert_eq!(r["symbiot"]["tags"][0], "queue_shedding");
    assert_eq!(r["error"]["dropped_total"], 8);
    assert_eq!(r["error"]["dropped_by_category"]["metric"], 5);
    assert_eq!(r["error"]["dropped_by_category"]["dns"], 3);
    assert_eq!(q.admitted(), 1);
    assert_eq!(q.dropped_lifetime(), 8);
    // The report itself is P0, so it cannot be shed by the condition it reports.
    assert_eq!(priority_of("agent", "error"), Priority::P0);

    // Counts reset, so each report covers its own interval rather than being a
    // running total that only ever grows.
    assert_eq!(q.drops().total, 0);
    assert_eq!(q.dropped_lifetime(), 8, "interval reset must not erase lifetime loss");
    assert_eq!(q.dropped_by_category_lifetime()["metric"], 5);
    assert_eq!(q.dropped_by_category_lifetime()["dns"], 3);
    let totals = q.totals();
    assert_eq!(totals.admitted, 1);
    assert_eq!(totals.dropped, totals.dropped_by_category.values().sum::<u64>());
    assert_eq!(totals.depth, 1);
}

#[test]
fn queue_health_observation_counts_each_drop_once() {
    let q = EventQueue::new(QueueConfig { capacity: 1, rate_limit_eps: 1_000_000, burst: 1_000_000 });
    let health = symbiotd::health::Health::new("test");
    assert!(q.emit("process", "start", ev("process", "start")));
    for _ in 0..5 { assert!(!q.emit("file", "access", ev("file", "access"))); }
    health.observe_queue_totals(q.admitted(), q.dropped_lifetime(), q.dropped_by_category_lifetime());
    health.observe_queue_totals(q.admitted(), q.dropped_lifetime(), q.dropped_by_category_lifetime());
    assert_eq!(health.status()["dropped"], 5);
    assert_eq!(health.status()["pipeline"]["counts"]["queue_admitted"], 1);
    assert_eq!(health.status()["pipeline"]["counts"]["queue_dropped"], 5);
    q.shedding_report(Duration::from_millis(0)).unwrap();
    assert!(!q.emit("file", "access", ev("file", "access")));
    health.observe_queue_totals(q.admitted(), q.dropped_lifetime(), q.dropped_by_category_lifetime());
    assert_eq!(health.status()["dropped"], 6);
    assert_eq!(health.status()["pipeline"]["counts"]["queue_dropped"], 6);
    assert_eq!(health.status()["pipeline"]["queue_dropped_by_category"]["file"], 6);
}

#[test]
fn no_report_before_the_interval_elapses() {
    let q = EventQueue::new(QueueConfig { capacity: 1, rate_limit_eps: 1_000_000,
                                          burst: 1_000_000 });
    q.emit("process", "start", ev("process", "start"));
    q.emit("metric", "info", ev("metric", "info"));   // dropped
    assert!(q.drops().total > 0);
    assert!(q.shedding_report(Duration::from_secs(10)).is_none(),
            "10 s has not elapsed");
}


// -------------------- health-and-metrics 2: pause_resume, as ONE flag

/// `capture.pause` stops emission AND sets the reported state, because they
/// are the same flag.
///
/// They used to be two: one in `Health` for `system.status` and one in
/// `EventQueue` for discarding, with nothing linking them. Two flags that
/// must agree will eventually disagree, and the two ways of disagreeing are
/// both bad — reporting `capturing` while dropping everything, or reporting
/// `paused` while still emitting.
#[test]
fn pause_resume() {
    use symbiotd::health::{CaptureState, Health};
    use symbiotd::queue::{EventQueue, QueueConfig};

    let health = std::sync::Arc::new(Health::new("0.1.0"));
    let queue = EventQueue::new(QueueConfig {
        capacity: 100,
        rate_limit_eps: 10_000,
        burst: 10_000,
    });
    queue.share_paused_flag(health.share_paused_flag());

    // Both start capturing.
    assert_eq!(health.state(), CaptureState::Capturing);
    assert!(!queue.is_paused());
    assert!(queue.emit("process", "start", ev("process", "start")));
    assert_eq!(queue.len(), 1);

    // Pausing through HEALTH stops the queue too.
    health.set_paused(true);
    assert_eq!(health.state(), CaptureState::Paused);
    assert_eq!(health.status()["capture"], "paused");
    assert!(queue.is_paused(), "the queue must see the pause");
    assert!(!queue.emit("process", "start", ev("process", "start")));
    assert_eq!(queue.len(), 1, "nothing was admitted while paused");
    // Behaviour 6: not counted as a drop. A paused Agent is not dropping
    // events, it is not recording them.
    assert_eq!(queue.drops().total, 0);

    // Resuming through HEALTH restores the queue.
    health.set_paused(false);
    assert_eq!(health.state(), CaptureState::Capturing);
    assert!(!queue.is_paused());
    assert!(queue.emit("process", "start", ev("process", "start")));
    assert_eq!(queue.len(), 2);

    // And the other direction: pausing through the QUEUE is reported by
    // health. Whichever side a future `capture.pause` calls, both move.
    queue.set_paused(true);
    assert_eq!(health.state(), CaptureState::Paused,
               "status must report a pause set on the queue");
    assert_eq!(health.status()["capture"], "paused");
    queue.set_paused(false);
    assert_eq!(health.state(), CaptureState::Capturing);

    // The probes stay attached — this is a flag, not a teardown, which is why
    // the queue still holds what it had.
    assert_eq!(queue.len(), 2, "pausing discarded nothing already queued");

    // A queue with no shared flag still works on its own, so the sharing is
    // an addition rather than a requirement.
    let lone = EventQueue::new(QueueConfig {
        capacity: 10, rate_limit_eps: 100, burst: 100,
    });
    assert!(!lone.is_paused());
    lone.set_paused(true);
    assert!(lone.is_paused());
    assert_eq!(health.state(), CaptureState::Capturing,
               "an unshared queue must not move health");
}
