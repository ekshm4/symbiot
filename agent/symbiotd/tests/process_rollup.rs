//! `03-agent/03-event-pipeline/process-network-rollup` — the seven inc-1 behaviours.

use std::time::{Duration, Instant};
use symbiotd::destinations::{Observation, Signals, Table, Verdict};
use symbiotd::rollup::*;

/// A table where the given IPs carry the given verdicts. The rollup must take
/// its verdicts from HERE, never decide one itself.
fn table(entries: &[(&str, Verdict)]) -> Table {
    let mut t = Table::new(100, 90);
    for (ip, v) in entries {
        t.observe(Observation {
            ip,
            now: "2026-10-08T10:00:00Z",
            bytes_out: 1,
            bytes_in: 1,
            country: Some("DE"),
            city: Some("Frankfurt"),
            asn: Some(64512),
            as_org: Some("Example"),
            program: None,
            domain: None,
            signals: Signals::default(),
        });
        if *v != Verdict::Ok {
            t.set_verdict(ip, *v, "user:ek", "2026-10-08T10:00:00Z")
                .expect("record exists");
        }
    }
    t
}

fn pid(p: u32) -> Pid {
    Pid { pid: p, start_ms: 1_000 }
}

fn conn<'a>(p: &Pid, exe: &'a str, ip: &'a str, open: bool, now_ms: u64) -> Conn<'a> {
    Conn {
        pid: p.clone(),
        exe,
        exe_hash: "h-chrome",
        dest_ip: ip,
        bytes_out: 100,
        bytes_in: 50,
        open,
        now_ms,
    }
}

/// 1. Counters per process (pid + start time) and per executable, with
///    destination counts by verdict joined from the cache.
#[test]
fn counts_per_process_and_exe() {
    let t = table(&[("9.9.9.9", Verdict::Ok), ("1.2.3.4", Verdict::Flagged)]);
    let mut r = Rollup::new(30, 5000);
    let p = pid(42);
    r.on_event(&conn(&p, "/opt/chrome", "9.9.9.9", true, 0), &t);
    r.on_event(&conn(&p, "/opt/chrome", "1.2.3.4", true, 1), &t);
    r.on_event(&conn(&p, "/opt/chrome", "9.9.9.9", true, 2), &t);

    let s = r.snapshot(Some(&p), None);
    assert_eq!(s.len(), 1);
    let c = &s[0].counts;
    assert_eq!(c.total, 3, "every start counts");
    assert_eq!(c.open, 3);
    assert_eq!(c.unique_destinations, 2, "two distinct IPs, three connections");
    assert_eq!(c.bytes_out, 300);
    assert_eq!(c.bytes_in, 150);
    assert_eq!((c.ok, c.watch, c.flagged), (1, 0, 1), "verdicts come from the cache");

    // A close decrements open and leaves total alone — total is the window's
    // history, open is the present.
    r.on_event(&conn(&p, "/opt/chrome", "9.9.9.9", false, 3), &t);
    let c = r.snapshot(Some(&p), None)[0].counts.clone();
    assert_eq!((c.open, c.total), (2, 3));

    // A REUSED pid with a different start time is a different process. Merging
    // them would attribute one program's connections to another.
    let reused = Pid { pid: 42, start_ms: 9_999 };
    r.on_event(&conn(&reused, "/usr/bin/other", "9.9.9.9", true, 4), &t);
    assert_eq!(r.snapshot(Some(&p), None)[0].counts.total, 3);
    assert_eq!(r.snapshot(Some(&reused), None)[0].counts.total, 1);
    assert_eq!(r.tracked(), 2);
}

/// 2. Exited rollups stay queryable for the keep window, then fold into the
///    executable's totals.
#[test]
fn exited_fold() {
    let t = table(&[("9.9.9.9", Verdict::Ok)]);
    let mut r = Rollup::new(30, 5000); // 30 min
    let p = pid(7);
    r.on_event(&conn(&p, "/opt/chrome", "9.9.9.9", true, 0), &t);
    r.on_exit(&p, 1_000);

    // Still queryable inside the window, and no longer counted as open.
    assert_eq!(r.fold_expired(1_000 + 29 * 60_000, &t), 0);
    let s = r.snapshot(Some(&p), None);
    assert_eq!(s.len(), 1, "an exited process stays queryable for the window");
    assert_eq!(s[0].counts.open, 0, "an exited process has no open connections");
    assert!(r.exe_totals("h-chrome").is_none(), "not folded yet");

    // Past the window it folds; the numbers survive in the executable total.
    assert_eq!(r.fold_expired(1_000 + 30 * 60_000, &t), 1);
    assert!(r.snapshot(Some(&p), None).is_empty());
    let e = r.exe_totals("h-chrome").expect("folded into the executable");
    assert_eq!(e.total, 1);
    assert_eq!(e.bytes_out, 100);
    assert_eq!(e.unique_destinations, 1);

    // A RUNNING process is never folded, however old.
    let live = pid(8);
    r.on_event(&conn(&live, "/opt/chrome", "9.9.9.9", true, 0), &t);
    assert_eq!(r.fold_expired(u64::MAX / 2, &t), 0);
    assert_eq!(r.snapshot(Some(&live), None).len(), 1);
}

/// 3. Worst verdict wins, and the line names the destination and the reason.
#[test]
fn verdict_line_test() {
    let t = table(&[
        ("9.9.9.9", Verdict::Ok),
        ("1.2.3.4", Verdict::Watch),
        ("5.6.7.8", Verdict::Flagged),
    ]);
    let mut r = Rollup::new(30, 5000);
    let p = pid(1);
    for _ in 0..45 {
        r.on_event(&conn(&p, "/opt/chrome", "9.9.9.9", true, 0), &t);
    }
    let clean = &r.snapshot(Some(&p), None)[0];
    assert_eq!(verdict_line(clean, &t, |_| None), "chrome · 45 connections · all clean");

    // One watch destination among clean ones lifts the line to watch.
    let q = pid(2);
    r.on_event(&conn(&q, "/usr/bin/update-helper", "9.9.9.9", true, 0), &t);
    r.on_event(&conn(&q, "/usr/bin/update-helper", "1.2.3.4", true, 1), &t);
    let e = r.snapshot(Some(&q), None).remove(0);
    assert_eq!(
        verdict_line(&e, &t, |ip| (ip == "1.2.3.4").then(|| "new country for this program".into())),
        "update-helper · 2 connections · watch: new country for this program"
    );

    // A flagged destination outranks a watch one, and the line names the
    // flagged one — not whichever happened to be seen first.
    r.on_event(&conn(&q, "/usr/bin/update-helper", "5.6.7.8", true, 2), &t);
    let e = r.snapshot(Some(&q), None).remove(0);
    let line = verdict_line(&e, &t, |ip| Some(format!("dest {ip}")));
    assert_eq!(line, "update-helper · 3 connections · flagged: dest 5.6.7.8");

    // Singular for one connection — the plain-language layer is user-facing.
    let s = pid(3);
    r.on_event(&conn(&s, "/usr/bin/curl", "5.6.7.8", true, 0), &t);
    let e = r.snapshot(Some(&s), None).remove(0);
    assert!(
        verdict_line(&e, &t, |_| None).starts_with("curl · 1 connection · flagged"),
        "{}",
        verdict_line(&e, &t, |_| None)
    );
}

/// 4. The two read tools: rollups sorted by connection count, and a program's
///    destinations with their verdicts.
#[test]
fn rollup_tools() {
    let t = table(&[("9.9.9.9", Verdict::Ok), ("5.6.7.8", Verdict::Flagged)]);
    let mut r = Rollup::new(30, 5000);
    let few = pid(1);
    let many = pid(2);
    r.on_event(&conn(&few, "/usr/bin/curl", "9.9.9.9", true, 0), &t);
    for _ in 0..5 {
        r.on_event(&conn(&many, "/opt/chrome", "5.6.7.8", true, 0), &t);
    }

    let all = r.snapshot(None, None);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].pid, many, "busiest first, so the answer is at the top");
    assert_eq!(all[1].pid, few);

    // Filters.
    assert_eq!(r.snapshot(Some(&few), None).len(), 1);
    assert_eq!(r.snapshot(None, Some("h-chrome")).len(), 2, "same exe_hash here");
    assert!(r.snapshot(None, Some("h-nothing")).is_empty());

    let d = r.destinations(Some(&many), None, &t);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0]["ip"], "5.6.7.8");
    assert_eq!(d[0]["verdict"], "flagged", "the verdict travels with the IP");

    let desc = tool_descriptors();
    assert_eq!(desc.len(), 2);
    for x in &desc {
        assert_eq!(x["effect"], "read");
        assert_eq!(x["confirm"], false, "a read must never ask for confirmation");
        assert!(x["actors"].as_array().unwrap().iter().any(|a| a == "human"));
    }
    let names: Vec<&str> = desc.iter().map(|d| d["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["network.process_rollup", "network.process_destinations"]);
}

/// 5. At most one publish per process per second.
#[test]
fn channel_throttle() {
    let mut r = Rollup::new(30, 5000);
    let a = pid(1);
    let b = pid(2);
    let t0 = Instant::now();
    assert!(r.should_publish(&a, t0), "the first update always goes out");
    assert!(!r.should_publish(&a, t0 + Duration::from_millis(999)));
    assert!(r.should_publish(&a, t0 + Duration::from_millis(1_000)));

    // The throttle is PER PROCESS: a busy program must not silence a quiet one.
    assert!(r.should_publish(&b, t0 + Duration::from_millis(1_000)));
    assert!(!r.should_publish(&b, t0 + Duration::from_millis(1_100)));
}

/// 6. The cap drops the oldest EXITED entry first and never a running one.
#[test]
fn bounded_memory() {
    let t = table(&[("9.9.9.9", Verdict::Ok)]);
    let mut r = Rollup::new(30, 2);
    let (old, new, live) = (pid(1), pid(2), pid(3));
    r.on_event(&conn(&old, "/a", "9.9.9.9", true, 0), &t);
    r.on_event(&conn(&new, "/b", "9.9.9.9", true, 0), &t);
    r.on_exit(&old, 100);
    r.on_exit(&new, 200);

    r.on_event(&conn(&live, "/c", "9.9.9.9", true, 0), &t);
    assert_eq!(r.tracked(), 2);
    assert!(r.snapshot(Some(&old), None).is_empty(), "oldest exited goes first");
    assert_eq!(r.snapshot(Some(&new), None).len(), 1, "newer exited stays");
    assert_eq!(r.snapshot(Some(&live), None).len(), 1);

    // All running and over the cap: nothing is dropped. A running program
    // dropped while it is still talking would make the rollup wrong about the
    // present, which is the one thing it must not be.
    let mut r2 = Rollup::new(30, 1);
    for i in 0..3 {
        r2.on_event(&conn(&pid(i), "/a", "9.9.9.9", true, 0), &t);
    }
    assert_eq!(r2.tracked(), 3, "running processes are never dropped");
}

/// 7. Symbiot's own processes carry `self: true`.
#[test]
fn self_processes_marked() {
    for exe in [
        "/usr/sbin/symbiotd",
        "/usr/libexec/symbiot-mediad",
        "/opt/symbiot/symbiot-app",
        "symbiot-sandbox",
    ] {
        assert!(is_self_exe(exe), "{exe} is one of ours");
    }
    for exe in ["/opt/chrome", "/usr/bin/curl", "/usr/bin/symbiot-ish", "symbiotdx"] {
        assert!(!is_self_exe(exe), "{exe} is not ours");
    }

    let t = table(&[("9.9.9.9", Verdict::Ok)]);
    let mut r = Rollup::new(30, 5000);
    let me = pid(1);
    let them = pid(2);
    r.on_event(&conn(&me, "/usr/sbin/symbiotd", "9.9.9.9", true, 0), &t);
    r.on_event(&conn(&them, "/opt/chrome", "9.9.9.9", true, 0), &t);
    assert!(r.snapshot(Some(&me), None)[0].is_self);
    assert!(!r.snapshot(Some(&them), None)[0].is_self);
}
