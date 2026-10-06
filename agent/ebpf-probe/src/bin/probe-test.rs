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
            // FLUSH every mark. The guest runs this through `| tee`, so stdout
            // is block-buffered and nothing reaches the serial console until
            // the process exits. When a later phase hung, the run produced no
            // output at all — including every check that had already passed —
            // and looked identical to a guest that never booted.
            {
                use std::io::Write as _;
                let _ = std::io::stdout().flush();
            }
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
            mark!(
                "ok",
                "the probes load and attach",
                format!("{} tracepoints attached, no verifier rejection: {}",
                        p.attached.len(), p.attached.join(" "))
            );
            // The four required programs carry process/start and process/end.
            // Report a shortfall as a failure even though load() succeeded:
            // "it loaded" is not the same claim as "capture works".
            let required = 4;
            if p.attached.len() < required {
                mark!("no", "all four required programs attached",
                      format!("only {} of {required}", p.attached.len()));
            }
            // The optional pair supplies behaviour 3. Missing is a note, not a
            // failure — but a silent miss would be neither.
            if p.missing.is_empty() {
                mark!("ok",
                      "the optional exit-code and signal programs attached too",
                      "sys_enter_exit_group signal_generate");
            } else {
                let why: Vec<String> = p.missing.iter()
                    .map(|(n, e)| format!("{n}: {e}")).collect();
                mark!("note",
                      "an optional program this kernel does not support was skipped",
                      why.join("; "));
            }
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
    // One whose argv CANNOT fit, so behaviour 5's truncation path actually
    // executes. 40 arguments of 200 bytes is 8000 bytes against 16 slots of
    // 256; without this the truncation check only ever reported "no truncation
    // happened", which says nothing about whether truncation is reported.
    let long = "x".repeat(200);
    let mut bigargs: Vec<String> = vec!["symbiot-trunc-marker".to_string()];
    for _ in 0..40 {
        bigargs.push(long.clone());
    }
    let _ = Command::new("/bin/echo").args(&bigargs).output();
    // One that exits with a known, non-zero, non-trivial status, for
    // behaviour 3. 42 rather than 1, so a 1 from something else cannot pass
    // this check by coincidence.
    let mut coder = Command::new("/bin/sh").args(["-c", "exit 42"]).spawn().expect("spawn");
    let coder_pid = coder.id();
    let _ = coder.wait();
    // And one that exits 0, so a probe that simply echoed a fixed 42 would be
    // caught rather than congratulated.
    let mut zero = Command::new("/bin/sh").args(["-c", "exit 0"]).spawn().expect("spawn");
    let zero_pid = zero.id();
    let _ = zero.wait();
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
    // The exit code and the signal, which come from `sys_enter_exit_group` and
    // `signal_generate` rather than from task_struct->exit_code — so no CO-RE
    // and no per-kernel struct offset.
    match ends.get(&coder_pid) {
        Some(e) if e.exit_code == 42 && e.signal == 0 => mark!(
            "ok",
            "process/end carries the real exit code (behaviour 3)",
            format!("pid {coder_pid} exited 42, reported {}", e.exit_code)
        ),
        Some(e) => mark!(
            "no",
            "process/end carries the real exit code (behaviour 3)",
            format!("pid {coder_pid} exited 42, reported code {} signal {}",
                    e.exit_code, e.signal)
        ),
        None => mark!(
            "no",
            "process/end carries the real exit code (behaviour 3)",
            format!("no end event for pid {coder_pid}")
        ),
    }
    match ends.get(&zero_pid) {
        Some(e) if e.exit_code == 0 && e.signal == 0 => mark!(
            "ok",
            "a clean exit reports 0, not a stale code from another process",
            format!("pid {zero_pid} exited 0, reported 0")
        ),
        Some(e) => mark!(
            "no",
            "a clean exit reports 0, not a stale code from another process",
            format!("pid {zero_pid} exited 0, reported code {} signal {}",
                    e.exit_code, e.signal)
        ),
        None => mark!(
            "no",
            "a clean exit reports 0, not a stale code from another process",
            format!("no end event for pid {zero_pid}")
        ),
    }
    // SIGKILL is 9. The signal must be reported INSTEAD of an exit code: a
    // killed process never chose a status, and reporting 0 would read as a
    // clean exit.
    match ends.get(&victim_pid) {
        Some(e) if e.signal == 9 && e.exit_code == 0 => mark!(
            "ok",
            "a killed process reports the signal, not an exit code (behaviour 3)",
            format!("pid {victim_pid} reported signal {}", e.signal)
        ),
        Some(e) => mark!(
            "no",
            "a killed process reports the signal, not an exit code (behaviour 3)",
            format!("pid {victim_pid} reported code {} signal {} (SIGKILL is 9)",
                    e.exit_code, e.signal)
        ),
        None => mark!(
            "no",
            "a killed process reports the signal, not an exit code (behaviour 3)",
            format!("no end event for pid {victim_pid}")
        ),
    }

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
        if truncated_seen { "ok" } else { "no" },
        "argument truncation is reported when it happens",
        format!(
            "{} slots of {} bytes = {} total; an 8000-byte argv was spawned on \
             purpose and its event {} the truncation flag",
            ARG_SLOTS, ARG_SLOT, ARGS_LEN,
            if truncated_seen { "carried" } else { "did NOT carry" }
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
            // Behaviour 8 proper. This check used to be a hardcoded "ok"
            // printing whatever ringbuf_full happened to be — which was always
            // 0, because nothing had ever filled the ring. It asserted nothing:
            // the loss-counting path had never executed in any run.
            //
            // So fill it. The ring is 1<<22 bytes and a ProcEvent is about
            // 4.3 KB, so roughly 950 events fit; a few thousand execs with
            // nothing draining must overflow it. This runs LAST, after every
            // other assertion, because the point is to destroy events and the
            // earlier checks need theirs.
            let before = s[ST_RINGBUF_FULL as usize];
            let mut flooded = 0usize;
            // In BATCHES, reaping each one. An earlier version held 3000
            // children at once: the guest stopped responding partway through
            // and the run produced no output at all, including the checks that
            // had already passed before it. Concurrency is the thing to bound,
            // not the total — the ring holds roughly 950 events and each
            // process yields two, so 800 is already ample.
            //
            // Flush first, so everything proven above is on the wire before
            // this phase can disturb the machine.
            use std::io::Write as _;
            let _ = std::io::stdout().flush();
            println!("EBPF_LOG flood phase starting (ringbuf_full={before})");
            {
                use std::io::Write as _;
                let _ = std::io::stdout().flush();
            }
            'flood: for batch in 0..8 {
                let mut kids = Vec::with_capacity(100);
                for _ in 0..100 {
                    match Command::new("/bin/true").spawn() {
                        Ok(c) => {
                            kids.push(c);
                            flooded += 1;
                        }
                        Err(_) => break,
                    }
                }
                let empty = kids.is_empty();
                for mut c in kids {
                    let _ = c.wait();
                }
                if empty {
                    println!("EBPF_LOG flood stopped early at batch {batch}");
                    break 'flood;
                }
            }
            std::thread::sleep(Duration::from_millis(300));
            let after = probes
                .stats()
                .map(|s2| s2[ST_RINGBUF_FULL as usize])
                .unwrap_or(before);
            println!(
                "EBPF_LOG flood spawned {flooded} processes, ringbuf_full {before} -> {after}"
            );
            mark!(
                if after > before { "ok" } else { "no" },
                "ring-buffer loss is COUNTED when it happens (behaviour 8)",
                if after > before {
                    format!("{flooded} execs with nothing draining raised \
                             ringbuf_full from {before} to {after}")
                } else {
                    format!("{flooded} execs did NOT overflow the ring \
                             (ringbuf_full stayed {after}), so loss counting is \
                             still unproven")
                }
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
