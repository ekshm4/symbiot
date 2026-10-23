//! process-and-privileges behaviours 1, 2, 4, 5 and 8 (the parts testable
//! without being PID 1 under systemd; the socket, shutdown and agent/start
//! halves are covered end to end by tests/end-to-end.py).

use std::path::{Path, PathBuf};
use std::time::Duration;
use symbiotd::runtime::{
    check_kernel, end_event, parse_kernel, shutdown_order, start_event, watchdog_interval,
    KernelVerdict, ProcessLock, Stage, StageLog, MIN_KERNEL, STARTUP_ORDER,
};

fn tmp(tag: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("symbiotd-rt-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).expect("tmpdir");
    p
}

#[test]
fn the_lock_is_exclusive_and_released_when_the_holder_drops() {
    // Behaviour 1.
    let d = tmp("lock");
    let path = d.join("symbiotd.lock");
    let first = ProcessLock::acquire(&path).expect("the first holder gets it");
    let second = ProcessLock::acquire(&path);
    assert!(second.is_err(), "a second holder must be refused");
    assert_eq!(second.unwrap_err(), "another symbiotd is running");
    drop(first);
    // flock is released by the kernel with the fd, so the next start succeeds
    // without anyone having unlinked a pid file.
    ProcessLock::acquire(&path).expect("released when the holder went away");
}

#[test]
fn the_lock_survives_the_file_already_existing() {
    // A crashed Agent leaves the file behind. If existence were the lock, that
    // would look like a running Agent forever.
    let d = tmp("stale");
    let path = d.join("symbiotd.lock");
    std::fs::write(&path, b"stale").expect("write");
    ProcessLock::acquire(&path).expect("a leftover file is not a held lock");
}

#[test]
fn kernel_versions_parse() {
    assert_eq!(parse_kernel("5.15.0-53-generic"), Some((5, 15)));
    assert_eq!(parse_kernel("6.1.0-53-cloud-amd64"), Some((6, 1)));
    assert_eq!(parse_kernel("7.0.0-31-generic"), Some((7, 0)));
    assert_eq!(parse_kernel("nonsense"), None);
}

#[test]
fn an_old_kernel_or_missing_btf_is_refused_with_a_reason_naming_the_requirement() {
    // Behaviour 2.
    let d = tmp("kernel");
    let btf = d.join("vmlinux");
    std::fs::write(&btf, b"x").expect("write");

    match check_kernel("5.4.0-200-generic", &btf) {
        KernelVerdict::TooOld { reason, .. } => {
            assert!(reason.contains("5.15"), "must name the requirement: {reason}");
            assert!(reason.contains("5.4.0"), "and what was found: {reason}");
        }
        other => panic!("expected TooOld, got {other:?}"),
    }
    assert!(matches!(check_kernel("5.15.0-53-generic", &btf), KernelVerdict::Ok { .. }));
    assert!(matches!(check_kernel("7.0.0-31-generic", &btf), KernelVerdict::Ok { .. }));

    match check_kernel("6.1.0-53", Path::new("/nonexistent/vmlinux")) {
        KernelVerdict::NoBtf { reason } => {
            assert!(reason.contains("CONFIG_DEBUG_INFO_BTF"),
                    "must say what is needed, not just what is missing: {reason}");
        }
        other => panic!("expected NoBtf, got {other:?}"),
    }
    assert_eq!(MIN_KERNEL, (5, 15));
}

#[test]
fn the_startup_order_is_the_one_the_spec_lists() {
    // Behaviour 4: lock -> kernel check -> config -> storage -> redactor ->
    // pipeline -> executor -> modules -> tool API.
    let names: Vec<&str> = STARTUP_ORDER.iter().map(|s| s.name()).collect();
    assert_eq!(names, vec!["lock", "kernel check", "config", "storage", "redactor",
                           "pipeline", "executor", "modules", "tool API"]);
}

#[test]
fn each_stage_records_a_duration_in_order() {
    // Behaviour 4's "each stage logs start and duration" — recorded so it can
    // be asserted, rather than being only a side effect of logging.
    let mut log = StageLog::default();
    let a = log.run(Stage::Lock, || 1);
    let b = log.run(Stage::Config, || 2);
    assert_eq!((a, b), (1, 2));
    assert_eq!(log.order(), vec![Stage::Lock, Stage::Config]);
    assert_eq!(log.entries.len(), 2);
}

#[test]
fn shutdown_is_the_reverse_of_startup() {
    // Behaviour 5.
    let mut expected = STARTUP_ORDER.to_vec();
    expected.reverse();
    assert_eq!(shutdown_order(), expected);
    assert_eq!(shutdown_order()[0], Stage::ToolApi, "the API stops first");
    assert_eq!(*shutdown_order().last().unwrap(), Stage::Lock, "the lock goes last");
}

#[test]
fn the_watchdog_interval_is_half_of_watchdog_usec() {
    // Behaviour 7.
    std::env::set_var("WATCHDOG_USEC", "30000000");
    assert_eq!(watchdog_interval(), Some(Duration::from_secs(15)));
    std::env::set_var("WATCHDOG_USEC", "0");
    assert_eq!(watchdog_interval(), None, "0 means no watchdog, not an interval of 0");
    std::env::remove_var("WATCHDOG_USEC");
    assert_eq!(watchdog_interval(), None);
}

#[test]
fn agent_start_and_end_carry_version_kernel_and_uptime() {
    // Behaviour 8.
    let s = start_event("0.1.0", "6.1.0", "2026-10-06T08:00:00.000000Z");
    assert_eq!(s["event"]["category"], "agent");
    assert_eq!(s["event"]["type"], "start");
    assert_eq!(s["symbiot"]["agent"]["version"], "0.1.0");
    assert_eq!(s["symbiot"]["agent"]["kernel"], "6.1.0");

    let e = end_event("0.1.0", "6.1.0", Duration::from_secs(3_600), "2026-10-06T09:00:00.000000Z");
    assert_eq!(e["event"]["type"], "end");
    assert_eq!(e["symbiot"]["agent"]["uptime_s"], 3600);
}
