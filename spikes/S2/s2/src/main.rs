//! S2 spike loader: run one measured phase and print a JSON line.
//! Measures the capture layer's real cost by A/B — the same workload with the
//! probes attached and with `--no-probes` — because the BPF program's CPU is
//! charged to whichever process triggers the event, not to the agent.
//!
//! Usage: sudo ./s2 --phase <idle|normal|flood> [--seconds N] [--rate N]
//!                 [--no-probes] [--limits] [--quiet]
//! Throwaway spike code.
use std::{
    net::UdpSocket,
    os::fd::AsRawFd,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

use aya::{
    maps::{Array, PerCpuArray, RingBuf},
    programs::{KProbe, TracePoint},
    Ebpf,
};
use s2_common::*;

const BPF: &[u8] = aya::include_bytes_aligned!(concat!(env!("S2_EBPF_OBJ")));

// ---------------------------------------------------------------- measurement

fn mono_ns() -> u64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64
}

fn clk_tck() -> f64 {
    unsafe { libc::sysconf(libc::_SC_CLK_TCK) as f64 }
}

/// Busy jiffies across all CPUs, from /proc/stat (total - idle - iowait).
fn system_busy_ticks() -> f64 {
    let s = std::fs::read_to_string("/proc/stat").unwrap_or_default();
    let line = s.lines().next().unwrap_or("");
    let v: Vec<f64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|x| x.parse::<f64>().ok())
        .collect();
    if v.len() < 5 {
        return 0.0;
    }
    let total: f64 = v.iter().sum();
    let idle = v[3] + v[4]; // idle + iowait
    total - idle
}

/// This process's own user+system jiffies.
fn self_cpu_ticks() -> f64 {
    let s = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    // utime is field 14, stime 15 (1-based), after the possibly-spaced comm in parens.
    let rest = match s.rfind(')') {
        Some(i) => &s[i + 1..],
        None => return 0.0,
    };
    let f: Vec<&str> = rest.split_whitespace().collect();
    if f.len() < 13 {
        return 0.0;
    }
    let u: f64 = f[11].parse().unwrap_or(0.0);
    let k: f64 = f[12].parse().unwrap_or(0.0);
    u + k
}

fn self_rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let pages: u64 = s.split_whitespace().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0);
    pages * 4 // 4 KiB pages
}

fn pct(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
    sorted[i.min(sorted.len() - 1)]
}

// ------------------------------------------------------------- load generator

/// Send UDP datagrams to our own bound address at `rate` per second for
/// `dur`. Nothing reads them, so they are dropped at the socket - the point is
/// to drive udp_sendmsg, which is the only event source that reaches 50k/s.
/// Pacing is per-millisecond batches so the generator itself stays cheap.
fn udp_flood(rate: u64, dur: Duration, threads: u64, sent: Arc<AtomicU64>, stop: Arc<AtomicBool>) {
    let per_thread = (rate / threads).max(1);
    let mut hs = Vec::new();
    for _ in 0..threads {
        let sent = sent.clone();
        let stop = stop.clone();
        hs.push(thread::spawn(move || {
            let sock = match UdpSocket::bind("127.0.0.1:0") {
                Ok(s) => s,
                Err(_) => return,
            };
            let me = sock.local_addr().unwrap();
            let buf = [0u8; 64];
            let per_tick = (per_thread / 1000).max(1);
            let tick = Duration::from_nanos((1_000_000_000 * per_tick / per_thread).max(1));
            let start = Instant::now();
            let mut n: u64 = 0;
            while start.elapsed() < dur && !stop.load(Ordering::Relaxed) {
                for _ in 0..per_tick {
                    if sock.send_to(&buf, me).is_ok() {
                        n += 1;
                    }
                }
                // Hold the average rate without burning a core on spin.
                let target = start + tick * ((n / per_tick) as u32);
                let now = Instant::now();
                if target > now {
                    thread::sleep(target - now);
                }
            }
            sent.fetch_add(n, Ordering::Relaxed);
        }));
    }
    for h in hs {
        let _ = h.join();
    }
}

/// A rough stand-in for "a normal desktop day": a trickle of UDP and TCP plus a
/// process every two seconds. Not a replay of real desktop traffic - see RESULT.md.
fn normal_load(dur: Duration, stop: Arc<AtomicBool>) {
    let s2 = stop.clone();
    let h = thread::spawn(move || {
        let start = Instant::now();
        while start.elapsed() < dur && !s2.load(Ordering::Relaxed) {
            let _ = std::process::Command::new("/bin/true").status();
            if let Ok(l) = std::net::TcpListener::bind("127.0.0.1:0") {
                let a = l.local_addr().unwrap();
                let _ = std::net::TcpStream::connect(a);
            }
            thread::sleep(Duration::from_millis(2000));
        }
    });
    let sent = Arc::new(AtomicU64::new(0));
    udp_flood(200, dur, 1, sent, stop);
    let _ = h.join();
}

// ---------------------------------------------------------------------- phases

struct Args {
    phase: String,
    seconds: u64,
    rate: u64,
    threads: u64,
    no_probes: bool,
    limits: bool,
    no_wakeup: bool,
    drain_ms: i32,
    quiet: bool,
}

fn parse_args() -> Args {
    let mut a = Args {
        phase: "idle".into(),
        seconds: 60,
        rate: 50_000,
        threads: 4,
        no_probes: false,
        limits: false,
        no_wakeup: false,
        drain_ms: 50,
        quiet: true,
    };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        match x.as_str() {
            "--phase" => a.phase = it.next().unwrap_or_default(),
            "--seconds" => a.seconds = it.next().and_then(|v| v.parse().ok()).unwrap_or(60),
            "--rate" => a.rate = it.next().and_then(|v| v.parse().ok()).unwrap_or(50_000),
            "--threads" => a.threads = it.next().and_then(|v| v.parse().ok()).unwrap_or(4),
            "--no-probes" => a.no_probes = true,
            "--limits" => a.limits = true,
            "--no-wakeup" => a.no_wakeup = true,
            "--drain-ms" => a.drain_ms = it.next().and_then(|v| v.parse().ok()).unwrap_or(50),
            "--verbose" => a.quiet = false,
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    a
}

fn main() {
    let args = parse_args();
    let ncpu = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) } as u64;
    let hz = clk_tck();

    let rl = libc::rlimit { rlim_cur: libc::RLIM_INFINITY, rlim_max: libc::RLIM_INFINITY };
    unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &rl) };

    // ---- attach (unless this is the no-probes arm of the A/B)
    let mut bpf: Option<Ebpf> = None;
    let mut load_ms = 0u128;
    if !args.no_probes {
        let t0 = Instant::now();
        let mut e = match Ebpf::load(BPF) {
            Ok(b) => b,
            Err(err) => {
                println!("LOAD FAILED: {err:?}");
                std::process::exit(1);
            }
        };
        for (prog, cat, name) in [
            ("sched_process_exec", "sched", "sched_process_exec"),
            ("sched_process_exit", "sched", "sched_process_exit"),
        ] {
            let p: &mut TracePoint = e.program_mut(prog).unwrap().try_into().unwrap();
            p.load().unwrap();
            p.attach(cat, name).unwrap();
        }
        for prog in ["tcp_connect", "udp_sendmsg"] {
            let p: &mut KProbe = e.program_mut(prog).unwrap().try_into().unwrap();
            p.load().unwrap();
            p.attach(prog, 0).unwrap();
        }
        load_ms = t0.elapsed().as_millis();

        // Per-source limits from performance-budget behavior 2, divided across
        // CPUs because the buckets are per-CPU.
        if args.limits || args.no_wakeup {
            let mut cfg: Array<_, u64> = Array::try_from(bpf_map(&mut e, "CFG")).unwrap();
            if args.limits {
                for (src, eps) in [(SRC_PROCESS, 5_000u64), (SRC_NETWORK, 5_000), (SRC_DNS, 2_000)] {
                    cfg.set(src, (eps / ncpu).max(1), 0).unwrap();
                }
            }
            if args.no_wakeup {
                cfg.set(CFG_NO_WAKEUP, 1u64, 0).unwrap();
            }
        }
        bpf = Some(e);
    }

    let mut ring = bpf.as_mut().map(|e| {
        RingBuf::try_from(e.take_map("EVENTS").expect("EVENTS map")).expect("ringbuf")
    });

    // ---- start the workload
    let dur = if args.phase == "flood" {
        Duration::from_secs(10)
    } else {
        Duration::from_secs(args.seconds)
    };
    let stop = Arc::new(AtomicBool::new(false));
    let sent = Arc::new(AtomicU64::new(0));
    let gen_handle = {
        let (p, r, t, s, st) =
            (args.phase.clone(), args.rate, args.threads, sent.clone(), stop.clone());
        thread::spawn(move || match p.as_str() {
            "flood" => udp_flood(r, dur, t, s, st),
            "normal" => normal_load(dur, st),
            _ => thread::sleep(dur),
        })
    };

    // ---- consume and measure
    let t_start = Instant::now();
    let sys0 = system_busy_ticks();
    let cpu0 = self_cpu_ticks();
    let mut peak_rss = self_rss_kb();
    let mut lat: Vec<u64> = Vec::with_capacity(1 << 20);
    let mut seen: u64 = 0;
    let mut rate_samples: Vec<(u64, u64)> = Vec::new(); // (ms since start, events)
    let mut last_mark = Instant::now();
    let mut last_seen = 0u64;

    while t_start.elapsed() < dur + Duration::from_secs(if args.phase == "flood" { 10 } else { 0 })
    {
        if let Some(r) = ring.as_mut() {
            let fd = r.as_raw_fd();
            let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
            unsafe { libc::poll(&mut pfd, 1, args.drain_ms) };
            while let Some(item) = r.next() {
                if item.len() < std::mem::size_of::<Record>() {
                    continue;
                }
                let rec: Record =
                    unsafe { std::ptr::read_unaligned(item.as_ptr() as *const Record) };
                seen += 1;
                let now = mono_ns();
                if now > rec.ts_ns && lat.len() < (1 << 21) {
                    lat.push(now - rec.ts_ns);
                }
            }
        } else {
            thread::sleep(Duration::from_millis(50));
        }
        if last_mark.elapsed() >= Duration::from_millis(200) {
            rate_samples.push((t_start.elapsed().as_millis() as u64, seen - last_seen));
            last_seen = seen;
            last_mark = Instant::now();
            let r = self_rss_kb();
            if r > peak_rss {
                peak_rss = r;
            }
        }
    }
    stop.store(true, Ordering::Relaxed);
    let _ = gen_handle.join();

    let elapsed_s = t_start.elapsed().as_secs_f64();
    let sys_busy = (system_busy_ticks() - sys0) / hz; // core-seconds
    let self_busy = (self_cpu_ticks() - cpu0) / hz;

    // ---- drop counters
    let (mut submitted, mut drop_ring, mut drop_rl) = (0u64, 0u64, 0u64);
    if let Some(e) = bpf.as_mut() {
        if let Ok(stats) = PerCpuArray::<_, u64>::try_from(bpf_map(e, "STATS")) {
            for (slot, out) in
                [(ST_SUBMITTED, &mut submitted), (ST_DROP_RINGFULL, &mut drop_ring), (ST_DROP_RATELIMIT, &mut drop_rl)]
            {
                if let Ok(vals) = stats.get(&slot, 0) {
                    *out = vals.iter().sum();
                }
            }
        }
    }

    // ---- recovery: ms after the flood window until the rate is back near idle
    let mut recovery_ms: i64 = -1;
    if args.phase == "flood" {
        let flood_end_ms = 10_000u64;
        let tail: Vec<&(u64, u64)> =
            rate_samples.iter().filter(|(ms, _)| *ms >= flood_end_ms).collect();
        let mut quiet_run = 0;
        for (ms, n) in tail {
            if *n < 100 {
                quiet_run += 1;
                if quiet_run >= 3 {
                    recovery_ms = (*ms as i64) - flood_end_ms as i64;
                    break;
                }
            } else {
                quiet_run = 0;
            }
        }
    }

    lat.sort_unstable();
    let gen_sent = sent.load(Ordering::Relaxed);
    println!(
        "S2 {{\"phase\":\"{}\",\"probes\":{},\"limits\":{},\"no_wakeup\":{},\"drain_ms\":{},\"elapsed_s\":{:.2},\
\"generated\":{},\"seen\":{},\"submitted\":{},\"drop_ringfull\":{},\"drop_ratelimit\":{},\
\"sys_core_seconds\":{:.3},\"sys_pct_of_one_core\":{:.3},\
\"self_core_seconds\":{:.3},\"self_pct_of_one_core\":{:.3},\
\"peak_rss_kb\":{},\"lat_us_p50\":{},\"lat_us_p99\":{},\"lat_us_max\":{},\
\"lat_samples\":{},\"recovery_ms\":{},\"load_ms\":{},\"ncpu\":{}}}",
        args.phase,
        !args.no_probes,
        args.limits,
        args.no_wakeup,
        args.drain_ms,
        elapsed_s,
        gen_sent,
        seen,
        submitted,
        drop_ring,
        drop_rl,
        sys_busy,
        100.0 * sys_busy / elapsed_s,
        self_busy,
        100.0 * self_busy / elapsed_s,
        peak_rss,
        pct(&lat, 0.50) / 1000,
        pct(&lat, 0.99) / 1000,
        lat.last().copied().unwrap_or(0) / 1000,
        lat.len(),
        recovery_ms,
        load_ms,
        ncpu,
    );
    if !args.quiet {
        eprintln!("rate samples (ms, events/200ms): {rate_samples:?}");
    }
}

/// `take_map` consumes the map; this keeps the call sites readable.
fn bpf_map(e: &mut Ebpf, name: &str) -> aya::maps::Map {
    e.take_map(name).unwrap_or_else(|| panic!("missing map {name}"))
}
