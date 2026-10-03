//! S10 spike: a stub `symbiotd` that is real enough to measure an install.
//! It runs the kernel preflight, attaches the S1 probes, tells systemd it is
//! ready, writes a `protected` marker and an event log, and pings the watchdog.
//! Throwaway spike code - no pipeline, no storage, no tool API.
use std::{
    io::Write,
    os::fd::AsRawFd,
    path::Path,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use aya::{
    maps::RingBuf,
    programs::{KProbe, TracePoint},
    Ebpf,
};
use symbiotd_common::*;

const BPF: &[u8] = aya::include_bytes_aligned!(concat!(env!("SYMBIOTD_EBPF_OBJ")));
const STATE_DIR: &str = "/var/lib/symbiot";
const MARKER: &str = "/var/lib/symbiot/protected";
const EVENT_LOG: &str = "/var/lib/symbiot/events.log";

/// Tell systemd something. Supports both abstract (@) and path sockets.
fn sd_notify(msg: &str) {
    let Ok(addr) = std::env::var("NOTIFY_SOCKET") else { return };
    unsafe {
        let fd = libc::socket(libc::AF_UNIX, libc::SOCK_DGRAM | libc::SOCK_CLOEXEC, 0);
        if fd < 0 {
            return;
        }
        let mut sa: libc::sockaddr_un = std::mem::zeroed();
        sa.sun_family = libc::AF_UNIX as u16;
        let bytes = addr.as_bytes();
        let n = bytes.len().min(sa.sun_path.len() - 1);
        for i in 0..n {
            // A leading '@' means the abstract namespace, which is a NUL byte.
            sa.sun_path[i] = if i == 0 && bytes[0] == b'@' { 0 } else { bytes[i] as libc::c_char };
        }
        let len = (std::mem::size_of::<libc::sa_family_t>() + n) as libc::socklen_t;
        libc::sendto(
            fd,
            msg.as_ptr() as *const libc::c_void,
            msg.len(),
            0,
            &sa as *const _ as *const libc::sockaddr,
            len,
        );
        libc::close(fd);
    }
}

struct Preflight {
    kernel: String,
    kernel_ok: bool,
    btf: bool,
    cgroup2: bool,
}

fn preflight() -> Preflight {
    let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let mut it = kernel.split(['.', '-']);
    let maj: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let min: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    // D-015: Linux 5.15+ with BTF.
    let kernel_ok = maj > 5 || (maj == 5 && min >= 15);
    let btf = Path::new("/sys/kernel/btf/vmlinux").exists();
    let cgroup2 = std::fs::read_to_string("/proc/mounts")
        .map(|m| m.lines().any(|l| l.contains("cgroup2")))
        .unwrap_or(false);
    Preflight { kernel, kernel_ok, btf, cgroup2 }
}

impl Preflight {
    fn ok(&self) -> bool {
        self.kernel_ok && self.btf && self.cgroup2
    }
    /// The plain requirement message (install-and-service behavior 2).
    fn complain(&self) {
        eprintln!("Symbiot cannot run on this system.");
        if !self.kernel_ok {
            eprintln!("  Needs Linux 5.15 or newer. This machine runs {}.", self.kernel);
        }
        if !self.btf {
            eprintln!("  Needs a kernel built with BTF (/sys/kernel/btf/vmlinux is missing).");
        }
        if !self.cgroup2 {
            eprintln!("  Needs cgroup v2 to be mounted.");
        }
        eprintln!("Nothing was installed or started.");
    }
}

fn now_unix() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pf = preflight();

    if args.iter().any(|a| a == "--preflight") {
        if pf.ok() {
            println!(
                "preflight OK: kernel {} · BTF yes · cgroup v2 yes",
                pf.kernel
            );
            return;
        }
        pf.complain();
        std::process::exit(1);
    }

    if !pf.ok() {
        pf.complain();
        sd_notify("STATUS=unsupported system\n");
        std::process::exit(1);
    }

    let t0 = Instant::now();
    let mut bpf = match Ebpf::load(BPF) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("symbiotd: could not load the capture probes: {e:?}");
            std::process::exit(1);
        }
    };
    for (prog, cat, name) in [
        ("sched_process_exec", "sched", "sched_process_exec"),
        ("sched_process_exit", "sched", "sched_process_exit"),
    ] {
        let p: &mut TracePoint = bpf.program_mut(prog).unwrap().try_into().unwrap();
        if let Err(e) = p.load().and_then(|_| p.attach(cat, name).map(|_| ())) {
            eprintln!("symbiotd: {prog} did not attach: {e:?}");
            std::process::exit(1);
        }
    }
    for prog in ["tcp_connect", "udp_sendmsg"] {
        let p: &mut KProbe = bpf.program_mut(prog).unwrap().try_into().unwrap();
        if let Err(e) = p.load().and_then(|_| p.attach(prog, 0).map(|_| ())) {
            eprintln!("symbiotd: {prog} did not attach: {e:?}");
            std::process::exit(1);
        }
    }
    let attach_ms = t0.elapsed().as_millis();

    let _ = std::fs::create_dir_all(STATE_DIR);
    let _ = std::fs::write(
        MARKER,
        format!("protected_since={}\nattach_ms={}\nkernel={}\n", now_unix(), attach_ms, pf.kernel),
    );
    eprintln!("symbiotd: protecting this machine (probes attached in {attach_ms} ms)");
    sd_notify("READY=1\nSTATUS=protecting this machine\n");

    let mut ring =
        RingBuf::try_from(bpf.take_map("EVENTS").expect("EVENTS map")).expect("ring buffer");
    let mut log = std::fs::OpenOptions::new().create(true).append(true).open(EVENT_LOG).ok();
    let mut last_ping = Instant::now();
    let mut count: u64 = 0;

    loop {
        let fd = ring.as_raw_fd();
        let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, 200) };
        while let Some(item) = ring.next() {
            if item.len() < std::mem::size_of::<Record>() {
                continue;
            }
            let rec: Record = unsafe { std::ptr::read_unaligned(item.as_ptr() as *const Record) };
            count += 1;
            if let Some(f) = log.as_mut() {
                // Keep the spike's log small: first 2000 events, then just count.
                if count <= 2000 {
                    let comm = String::from_utf8_lossy(&rec.comm)
                        .trim_end_matches('\0')
                        .to_string();
                    let _ = writeln!(
                        f,
                        "{} kind={} pid={} uid={} comm={}",
                        now_unix(), rec.kind, rec.tgid, rec.uid, comm
                    );
                }
            }
        }
        // WatchdogSec=30s in the unit, so ping well inside it.
        if last_ping.elapsed() >= Duration::from_secs(10) {
            sd_notify(&format!("WATCHDOG=1\nSTATUS=protecting this machine ({count} events)\n"));
            last_ping = Instant::now();
        }
    }
}
