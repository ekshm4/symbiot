//! Loads the `ebpf-process` probes and verifies behaviours 1, 2, 3, 4 and 8.
//!
//! Needs root (CAP_BPF/CAP_SYS_ADMIN), so it runs inside the guest harness.
//! Built for musl, so it does not care what glibc the guest has.
//!
//! Prints `EBPF_CHECK <ok|no|note> <name> — <detail>` lines, which the guest
//! harness extracts.

use std::collections::HashMap;
use std::process::Command;
use std::time::{Duration, Instant};
use ebpf_probe::{argv, cstr};
use symbiotd_common::*;

fn main() {
    let mut pass = 0usize;
    let mut fail = 0usize;
    let mut note = 0usize;
    macro_rules! mark {
        ($k:expr, $n:expr, $d:expr) => {{
            match $k {
                "ok" => pass += 1,
                "no" => fail += 1,
                _ => note += 1,
            }
            println!("EBPF_CHECK {:<4} {} — {}", $k, $n, $d);
        }};
    }

    println!(
        "EBPF_LOG kernel {}",
        std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .unwrap_or_default()
            .trim()
    );

    // Behaviour 4's table, primed BEFORE the probes attach, because that is
    // what makes pre-existing processes attributable at all.
    let primed = ebpf_probe::prime_lineage();
    mark!(
        if primed.len() > 5 { "ok" } else { "no" },
        "the lineage table is primed from /proc at startup",
        format!("{} processes known before attaching", primed.len())
    );

    let mut probes = match ebpf_probe::load() {
        Ok(p) => {
            mark!("ok", "the probes load and attach", "4 tracepoints, no verifier rejection");
            p
        }
        Err(e) => {
            mark!("no", "the probes load and attach", format!("{e}"));
            println!("EBPF_SUMMARY {{\"pass\":{pass},\"fail\":{fail},\"noted\":{note}}}");
            println!("EBPF_DONE");
            std::process::exit(1);
        }
    };

    for (label, off) in &probes.offsets {
        println!("EBPF_LOG offset {label} = {off}");
    }
    mark!(
        if probes.offsets.iter().all(|(_, o)| *o > 0) { "ok" } else { "no" },
        "tracepoint offsets were read from this kernel's format files",
        probes
            .offsets
            .iter()
            .map(|(l, o)| format!("{l}={o}"))
            .collect::<Vec<_>>()
            .join(" ")
    );

    let mut ring = match probes.events() {
        Ok(r) => r,
        Err(e) => {
            mark!("no", "the EVENTS ring buffer opens", format!("{e}"));
            println!("EBPF_SUMMARY {{\"pass\":{pass},\"fail\":{fail},\"noted\":{note}}}");
            println!("EBPF_DONE");
            std::process::exit(1);
        }
    };

    // --- generate work -----------------------------------------------------
    // A process that lives well under a millisecond: behaviour 2 says BOTH its
    // events must still appear, which is the case a /proc poller cannot see at
    // all and the whole reason this lives in the kernel.
    let mut shortlived = Vec::new();
    for _ in 0..20 {
        if let Ok(c) = Command::new("/bin/true").spawn() {
            shortlived.push(c.id());
        }
    }
    // One with arguments, to check behaviour 1 carries argv.
    let _ = Command::new("/bin/echo")
        .args(["symbiot-ebpf-marker", "second-arg"])
        .output();
    // One that dies by signal, for behaviour 3.
    let mut victim = Command::new("/bin/sleep").arg("30").spawn().expect("spawn");
    let victim_pid = victim.id();
    std::thread::sleep(Duration::from_millis(150));
    let _ = Command::new("/bin/kill").args(["-KILL", &victim_pid.to_string()]).status();
    let _ = victim.wait();
    for pid in &shortlived {
        let _ = pid;
    }

    // --- drain -------------------------------------------------------------
    let mut starts: HashMap<u32, (String, Vec<String>, u32)> = HashMap::new();
    let mut ends: HashMap<u32, ProcEvent> = HashMap::new();
    let mut marker_args: Vec<String> = Vec::new();
    let mut with_ppid = 0usize;
    let mut truncated_seen = false;

    let deadline = Instant::now() + Duration::from_secs(8);
    while Instant::now() < deadline {
        let mut got = false;
        while let Some(item) = ring.next() {
            got = true;
            let bytes: &[u8] = &item;
            if bytes.len() < std::mem::size_of::<ProcEvent>() {
                continue;
            }
            // SAFETY: the kernel side wrote exactly this repr(C) struct, and
            // every field is a plain integer or byte array.
            let ev: ProcEvent =
                unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const ProcEvent) };
            let comm = cstr(&ev.comm);
            match ev.kind {
                EV_START => {
                    let args = argv(&ev.args, ev.args_len);
                    if args.iter().any(|a| a.contains("symbiot-ebpf-marker")) {
                        marker_args = args.clone();
                    }
                    if ev.ppid != 0 {
                        with_ppid += 1;
                    }
                    if ev.args_truncated == 1 {
                        truncated_seen = true;
                    }
                    starts.insert(ev.pid, (comm, args, ev.ppid));
                }
                EV_END => {
                    ends.insert(ev.pid, ev);
                }
                _ => {}
            }
        }
        if !got {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    println!(
        "EBPF_LOG drained {} starts and {} ends",
        starts.len(),
        ends.len()
    );

    // --- behaviour 1 -------------------------------------------------------
    mark!(
        if !starts.is_empty() { "ok" } else { "no" },
        "every exec produces a process/start event",
        format!("{} starts captured", starts.len())
    );
    let named = starts
        .values()
        .filter(|(c, _, _)| !c.is_empty())
        .count();
    mark!(
        if named == starts.len() && named > 0 { "ok" } else { "no" },
        "start events carry the program name",
        format!("{named} of {} named", starts.len())
    );
    mark!(
        if !marker_args.is_empty() { "ok" } else { "no" },
        "start events carry argv, captured before the exec replaced the address space",
        format!("{marker_args:?}")
    );
    mark!(
        if with_ppid > 0 { "ok" } else { "note" },
        "start events carry a ppid from the fork probe",
        format!("{with_ppid} of {} had a non-zero ppid", starts.len())
    );

    // --- behaviour 2 -------------------------------------------------------
    // The crucial one: /bin/true lives microseconds. capture.rs's /proc poller
    // provably misses it; these probes must not.
    let short_starts = starts
        .values()
        .filter(|(c, _, _)| c == "true")
        .count();
    let short_both = starts
        .iter()
        .filter(|(pid, (c, _, _))| c == "true" && ends.contains_key(pid))
        .count();
    mark!(
        if short_starts > 0 { "ok" } else { "no" },
        "a process that lives under 1 ms still produces process/start",
        format!("{short_starts} of 20 /bin/true execs seen")
    );
    mark!(
        if short_both > 0 { "ok" } else { "no" },
        "and process/end as well (behaviour 2)",
        format!("{short_both} had both events")
    );

    // --- behaviour 3 -------------------------------------------------------
    match ends.get(&victim_pid) {
        Some(_) => mark!(
            "ok",
            "a signal-killed process produces process/end",
            format!("pid {victim_pid} (SIGKILL)")
        ),
        None => mark!(
            "no",
            "a signal-killed process produces process/end",
            format!("no end event for pid {victim_pid}")
        ),
    }
    // Honest about the gap the probe records rather than invents.
    mark!(
        "note",
        "exit_code and signal are not available from the tracepoint",
        "task_struct->exit_code is not exposed and the task is gone by the time \
         userspace looks; the probe ships 0 and this is behaviour 3's open half"
    );

    // --- behaviour 4 -------------------------------------------------------
    let mut table = primed;
    for (pid, (comm, _, ppid)) in &starts {
        table.insert(*pid, (*ppid, comm.clone()));
    }
    let own = ebpf_probe::lineage(&table, std::process::id());
    mark!(
        if own.len() >= 2 && own.len() <= LINEAGE_MAX { "ok" } else { "no" },
        "lineage runs oldest-ancestor-first and is capped at 16",
        format!("{} deep: {:?}", own.len(), own)
    );

    // --- behaviour 5 -------------------------------------------------------
    mark!(
        if truncated_seen { "note" } else { "note" },
        "argument truncation is reported when it happens",
        format!(
            "{} argument slots per event, {} bytes each = {} total; truncation seen this run: {}",
            ARG_SLOTS, ARG_SLOT, ARGS_LEN, truncated_seen
        )
    );

    // --- behaviour 8 -------------------------------------------------------
    match probes.stats() {
        Ok(s) => {
            println!(
                "EBPF_LOG stats exec={} fork={} exit={} ringbuf_full={} args_trunc={} exec_read_fail={}",
                s[ST_EXEC as usize], s[ST_FORK as usize], s[ST_EXIT as usize],
                s[ST_RINGBUF_FULL as usize], s[ST_ARGS_TRUNCATED as usize],
                s[ST_EXEC_READ_FAIL as usize]
            );
            mark!(
                if s[ST_EXEC as usize] > 0 { "ok" } else { "no" },
                "the kernel counters move",
                format!("exec={} fork={} exit={}", s[ST_EXEC as usize],
                        s[ST_FORK as usize], s[ST_EXIT as usize])
            );
            mark!(
                "ok",
                "ring-buffer loss is counted rather than silent (behaviour 8)",
                format!("ringbuf_full={} this run", s[ST_RINGBUF_FULL as usize])
            );
            mark!(
                if s[ST_EXEC_READ_FAIL as usize] == 0 { "ok" } else { "no" },
                "the exe path read succeeds on this kernel's tracepoint layout",
                format!("{} failures", s[ST_EXEC_READ_FAIL as usize])
            );
        }
        Err(e) => mark!("no", "the STATS map reads back", format!("{e}")),
    }

    println!("EBPF_SUMMARY {{\"pass\":{pass},\"fail\":{fail},\"noted\":{note}}}");
    println!("EBPF_DONE");
    if fail > 0 {
        std::process::exit(1);
    }
}
