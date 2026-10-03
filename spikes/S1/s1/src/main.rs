//! S1 spike loader: load the probes, report which attach, print events,
//! and print a one-line JSON summary for RESULT.md. Throwaway code.
//!
//! Usage: sudo ./s1 [--seconds N] [--exercise] [--quiet]
use std::{
    collections::BTreeMap,
    net::{Ipv4Addr, TcpListener, TcpStream, UdpSocket},
    os::fd::AsRawFd,
    time::{Duration, Instant},
};

use aya::{
    maps::RingBuf,
    programs::{KProbe, TracePoint},
    Ebpf,
};
use s1_common::*;

const BPF: &[u8] = aya::include_bytes_aligned!(concat!(env!("S1_EBPF_OBJ")));

struct Args {
    seconds: u64,
    exercise: bool,
    quiet: bool,
}

fn parse_args() -> Args {
    let mut a = Args { seconds: 10, exercise: false, quiet: false };
    let mut it = std::env::args().skip(1);
    while let Some(x) = it.next() {
        match x.as_str() {
            "--seconds" => a.seconds = it.next().and_then(|v| v.parse().ok()).unwrap_or(10),
            "--exercise" => a.exercise = true,
            "--quiet" => a.quiet = true,
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    a
}

fn kind_name(k: u32) -> &'static str {
    match k {
        KIND_EXEC => "exec",
        KIND_EXIT => "exit",
        KIND_TCP_CONNECT => "tcp_connect",
        KIND_UDP_SEND => "udp_send",
        KIND_DNS => "dns",
        _ => "unknown",
    }
}

fn read_trim(path: &str) -> String {
    std::fs::read_to_string(path).map(|s| s.trim().to_string()).unwrap_or_else(|_| "?".into())
}

fn os_name() -> String {
    std::fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| l.trim_start_matches("PRETTY_NAME=").trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "?".into())
}

/// Generate one event of every kind so a quiet VM still shows each probe works.
fn exercise() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        let _ = std::process::Command::new("/bin/true").status();
        if let Ok(l) = TcpListener::bind("127.0.0.1:0") {
            let addr = l.local_addr().unwrap();
            let _ = TcpStream::connect(addr);
        }
        if let Ok(u) = UdpSocket::bind("127.0.0.1:0") {
            // A minimal DNS query header + "example.com A"; nobody needs to answer.
            let q: [u8; 29] = [
                0x12, 0x34, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 7, b'e', b'x', b'a', b'm', b'p', b'l',
                b'e', 3, b'c', b'o', b'm', 0, 0, 1, 0, 1,
            ];
            let _ = u.send_to(&q, "127.0.0.53:53");
            let _ = u.send_to(b"x", "127.0.0.1:9");
        }
    });
}

fn main() {
    let args = parse_args();
    let kernel = read_trim("/proc/sys/kernel/osrelease");
    let arch = std::env::consts::ARCH;
    let btf = std::path::Path::new("/sys/kernel/btf/vmlinux").exists();
    println!("kernel {kernel} · {arch} · {} · BTF {}", os_name(), if btf { "yes" } else { "MISSING" });

    // Older kernels charge BPF maps against RLIMIT_MEMLOCK.
    let rl = libc::rlimit { rlim_cur: libc::RLIM_INFINITY, rlim_max: libc::RLIM_INFINITY };
    unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &rl) };

    let t0 = Instant::now();
    let mut bpf = match Ebpf::load(BPF) {
        Ok(b) => b,
        Err(e) => {
            println!("LOAD FAILED: {e:?}");
            summary(&kernel, arch, btf, &BTreeMap::new(), &BTreeMap::new(), 0, false);
            std::process::exit(1);
        }
    };

    let mut attach: BTreeMap<&str, String> = BTreeMap::new();
    for (prog, cat, name) in [
        ("sched_process_exec", "sched", "sched_process_exec"),
        ("sched_process_exit", "sched", "sched_process_exit"),
    ] {
        let r = (|| -> Result<(), String> {
            let p: &mut TracePoint = bpf.program_mut(prog).ok_or("missing")?.try_into().map_err(|e| format!("{e:?}"))?;
            p.load().map_err(|e| format!("{e:?}"))?;
            p.attach(cat, name).map_err(|e| format!("{e:?}"))?;
            Ok(())
        })();
        attach.insert(prog, r.map(|_| "ok".to_string()).unwrap_or_else(|e| e));
    }
    for prog in ["tcp_connect", "udp_sendmsg"] {
        let r = (|| -> Result<(), String> {
            let p: &mut KProbe = bpf.program_mut(prog).ok_or("missing")?.try_into().map_err(|e| format!("{e:?}"))?;
            p.load().map_err(|e| format!("{e:?}"))?;
            p.attach(prog, 0).map_err(|e| format!("{e:?}"))?;
            Ok(())
        })();
        attach.insert(prog, r.map(|_| "ok".to_string()).unwrap_or_else(|e| e));
    }
    let load_ms = t0.elapsed().as_millis();
    for (k, v) in &attach {
        println!("attach {k:<20} {}", if v == "ok" { "OK" } else { "FAILED" });
        if v != "ok" {
            println!("  {v}");
        }
    }
    println!("load+attach {load_ms} ms");

    let mut ring = RingBuf::try_from(bpf.take_map("EVENTS").expect("EVENTS map")).expect("ringbuf");
    if args.exercise {
        exercise();
    }

    let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
    let deadline = Instant::now() + Duration::from_secs(args.seconds);
    let fd = ring.as_raw_fd();
    while Instant::now() < deadline {
        let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, 100) };
        while let Some(item) = ring.next() {
            if item.len() < std::mem::size_of::<Record>() {
                continue;
            }
            let rec: Record = unsafe { std::ptr::read_unaligned(item.as_ptr() as *const Record) };
            let kind = kind_name(rec.kind);
            *counts.entry(kind).or_default() += 1;
            if !args.quiet {
                let comm = String::from_utf8_lossy(&rec.comm).trim_end_matches('\0').to_string();
                let dest = if rec.dport != 0 {
                    format!(" → {}:{}", Ipv4Addr::from(u32::from_be(rec.daddr)), rec.dport)
                } else {
                    String::new()
                };
                println!("{:<11} pid {:<7} uid {:<5} {comm}{dest}", kind, rec.tgid, rec.uid);
            }
        }
    }
    let all_ok = attach.values().all(|v| v == "ok");
    let kinds_seen = ["exec", "exit", "tcp_connect", "dns"].iter().all(|k| counts.contains_key(k));
    summary(&kernel, arch, btf, &attach, &counts, load_ms, all_ok && kinds_seen);
}

fn summary(
    kernel: &str,
    arch: &str,
    btf: bool,
    attach: &BTreeMap<&str, String>,
    counts: &BTreeMap<&str, u64>,
    load_ms: u128,
    pass: bool,
) {
    let a: Vec<String> = attach.iter().map(|(k, v)| format!("\"{k}\":{}", v == "ok")).collect();
    let c: Vec<String> = counts.iter().map(|(k, v)| format!("\"{k}\":{v}")).collect();
    println!(
        "S1_SUMMARY {{\"os\":\"{}\",\"kernel\":\"{kernel}\",\"arch\":\"{arch}\",\"btf\":{btf},\"load_ms\":{load_ms},\"attach\":{{{}}},\"events\":{{{}}},\"pass\":{pass}}}",
        os_name(),
        a.join(","),
        c.join(",")
    );
}
