//! S3 spike loader: drive the hard attribution cases and judge the result.
//! Usage: sudo ./s3 [--seconds N] [--reps N] [--no-docker] [--verbose]
use std::{
    collections::HashMap,
    os::fd::AsRawFd,
    os::unix::fs::MetadataExt,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use aya::{
    maps::{Array, PerCpuArray, RingBuf},
    programs::{KProbe, TracePoint},
    Ebpf,
};
use s3_common::*;

const BPF: &[u8] = aya::include_bytes_aligned!(concat!(env!("S3_EBPF_OBJ")));

/// Each workload connects to its own port so attribution can be checked
/// against what the program actually was.
struct Case {
    port: u16,
    name: &'static str,
    expect_exe: &'static str,
    expect_container: bool,
    /// Reported separately: the process exec'd before the probes attached, so
    /// the kernel cache cannot know it. Tests the /proc priming gap.
    preexisting: bool,
}

const CASES: &[Case] = &[
    Case { port: 19001, name: "curl in a loop",            expect_exe: "curl",  expect_container: false, preexisting: false },
    Case { port: 19002, name: "short-lived, exits at once", expect_exe: "bash",  expect_container: false, preexisting: false },
    Case { port: 19003, name: "inside a docker container",  expect_exe: "",      expect_container: true,  preexisting: false },
    Case { port: 19004, name: "in its own net namespace",   expect_exe: "bash",  expect_container: false, preexisting: false },
    Case { port: 19005, name: "fork without exec",          expect_exe: "bash",  expect_container: false, preexisting: false },
    Case { port: 19006, name: "exec'd BEFORE probes",       expect_exe: "bash",  expect_container: false, preexisting: true  },
];

// ------------------------------------------------------- tracepoint offsets

/// Field offsets differ between kernels, so read them rather than hardcode.
fn field_offset(tp: &str, field: &str) -> Option<u64> {
    let path = format!("/sys/kernel/tracing/events/{tp}/format");
    let text = std::fs::read_to_string(&path).ok()?;
    for line in text.lines() {
        let l = line.trim();
        if !l.starts_with("field:") {
            continue;
        }
        // e.g. "field:pid_t child_pid;\toffset:20;\tsize:4;\tsigned:1;"
        let decl = l.split(';').next()?;
        let name = decl.rsplit([' ', '*']).next()?;
        let name = name.trim_end_matches(|c: char| c == ']' || c.is_ascii_digit()).trim_end_matches('[');
        if name == field {
            for part in l.split(['\t', ' ']) {
                if let Some(v) = part.strip_prefix("offset:") {
                    return v.trim_end_matches(';').parse().ok();
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------- cgroup -> container

/// cgroup v2 ids are the cgroup directory's inode, so walk the hierarchy once
/// and remember inode -> path.
fn cgroup_map() -> HashMap<u64, String> {
    let mut out = HashMap::new();
    let mut stack = vec![std::path::PathBuf::from("/sys/fs/cgroup")];
    while let Some(dir) = stack.pop() {
        let Ok(md) = std::fs::metadata(&dir) else { continue };
        out.insert(md.ino(), dir.to_string_lossy().to_string());
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                stack.push(e.path());
            }
        }
    }
    out
}

/// A container id, and nothing else. A naive "a long hex run means a container"
/// rule is wrong: GNOME Terminal's own cgroup is
/// `vte-spawn-20e0da60-781a-4f01-8f6f-e57017a545d0.scope`, whose UUID segments
/// are 12 hex characters and matched happily. Require either a full 64-hex id or
/// a known runtime prefix with at least 32 hex after it.
const RUNTIME_PREFIXES: &[&str] =
    &["docker-", "crio-", "libpod-", "cri-containerd-", "containerd-", "docker/"];

fn container_id_from(path: &str) -> Option<String> {
    for raw in path.split('/') {
        let seg = raw
            .trim_end_matches(".scope")
            .trim_end_matches(".slice")
            .trim_end_matches(".service");
        // A bare 64-hex directory (cgroupfs driver, e.g. /docker/<64hex>).
        if seg.len() == 64 && seg.chars().all(|c| c.is_ascii_hexdigit()) {
            return Some(seg[..12].to_string());
        }
        for p in RUNTIME_PREFIXES {
            if let Some(rest) = seg.strip_prefix(*p) {
                if rest.len() >= 32 && rest.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Some(rest[..12].to_string());
                }
            }
        }
    }
    None
}

// ------------------------------------------------------------------ workloads

fn sh(cmd: &str) {
    let _ = Command::new("/bin/bash")
        .arg("-c")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn connect_snippet(port: u16) -> String {
    // /dev/tcp is a bash builtin, so this is one connect with no helper binary.
    format!("exec 3<>/dev/tcp/127.0.0.1/{port} 2>/dev/null; exec 3>&-")
}

fn run_workloads(reps: usize, use_docker: bool, docker_image: &str) {
    // 1. curl: a normal, long-ish lived program.
    for _ in 0..reps {
        sh(&format!(
            "curl -s --max-time 1 http://127.0.0.1:19001/ >/dev/null 2>&1 || true"
        ));
    }
    // 2. short-lived: bash connects and exits immediately.
    for _ in 0..reps {
        sh(&connect_snippet(19002));
    }
    // 3. a container.
    if use_docker {
        for _ in 0..(reps / 10).max(2) {
            sh(&format!(
                "docker run --rm {docker_image} bash -c '{}' >/dev/null 2>&1 || true",
                connect_snippet(19003)
            ));
        }
    }
    // 4. its own network namespace.
    for _ in 0..(reps / 5).max(2) {
        sh(&format!(
            "unshare -n bash -c 'ip link set lo up 2>/dev/null || true; {}'",
            connect_snippet(19004)
        ));
    }
    // 5. fork without exec: the subshell is a forked child that never execs, so
    //    attribution depends entirely on inheriting the parent's entry.
    for _ in 0..reps {
        sh(&format!("( {} )", connect_snippet(19005)));
    }
}

// ----------------------------------------------------------------------- main

fn main() {
    let mut seconds = 90u64;
    let mut reps = 50usize;
    let mut use_docker = true;
    let mut verbose = false;
    let mut prime = false;
    let mut image = "kalilinux/kali-rolling:latest".to_string();
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--seconds" => seconds = it.next().and_then(|v| v.parse().ok()).unwrap_or(90),
            "--reps" => reps = it.next().and_then(|v| v.parse().ok()).unwrap_or(50),
            "--no-docker" => use_docker = false,
            "--image" => image = it.next().unwrap_or(image),
            "--verbose" => verbose = true,
            "--prime" => prime = true,
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }

    // Started before load/attach on purpose: by the time the probes are up, this
    // process has already exec'd, so no exec event will ever be seen for it.
    let _pre = Command::new("/bin/bash")
        .arg("-c")
        .arg(format!("sleep 8; {}", connect_snippet(19006)))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    println!("pre-existing process started before the probes attach");

    let rl = libc::rlimit { rlim_cur: libc::RLIM_INFINITY, rlim_max: libc::RLIM_INFINITY };
    unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &rl) };

    let mut bpf = match Ebpf::load(BPF) {
        Ok(b) => b,
        Err(e) => {
            println!("LOAD FAILED: {e:?}");
            std::process::exit(1);
        }
    };

    // Offsets first: the programs read them out of CFG on every call.
    let exec_off = field_offset("sched/sched_process_exec", "filename").unwrap_or(8);
    let fork_ppid = field_offset("sched/sched_process_fork", "parent_pid").unwrap_or(24);
    let fork_cpid = field_offset("sched/sched_process_fork", "child_pid").unwrap_or(44);
    let cg_id = field_offset("cgroup/cgroup_mkdir", "id").unwrap_or(16);
    let cg_path = field_offset("cgroup/cgroup_mkdir", "path").unwrap_or(24);
    println!("tracepoint offsets: exec.filename={exec_off} fork.parent_pid={fork_ppid} fork.child_pid={fork_cpid} cgroup_mkdir.id={cg_id} cgroup_mkdir.path={cg_path}");
    {
        // map_mut, not take_map: taking the map removes it from the object and the
        // programs then have nothing to relocate against ("fd N is not pointing to
        // valid bpf_map" at load time).
        let mut cfg: Array<_, u64> =
            Array::try_from(bpf.map_mut("CFG").expect("CFG map")).expect("cfg");
        cfg.set(CFG_EXEC_FILENAME_OFF, exec_off, 0).unwrap();
        cfg.set(CFG_FORK_PARENT_PID_OFF, fork_ppid, 0).unwrap();
        cfg.set(CFG_FORK_CHILD_PID_OFF, fork_cpid, 0).unwrap();
        cfg.set(CFG_CGROUP_MKDIR_ID_OFF, cg_id, 0).unwrap();
        cfg.set(CFG_CGROUP_MKDIR_PATH_OFF, cg_path, 0).unwrap();
    }

    for (prog, cat, name) in [
        ("sched_process_exec", "sched", "sched_process_exec"),
        ("sched_process_fork", "sched", "sched_process_fork"),
        ("sched_process_exit", "sched", "sched_process_exit"),
        ("cgroup_mkdir", "cgroup", "cgroup_mkdir"),
    ] {
        let p: &mut TracePoint = bpf.program_mut(prog).unwrap().try_into().unwrap();
        p.load().unwrap();
        p.attach(cat, name).unwrap();
    }
    {
        let p: &mut KProbe = bpf.program_mut("tcp_connect").unwrap().try_into().unwrap();
        p.load().unwrap();
        p.attach("tcp_connect", 0).unwrap();
    }
    println!("probes attached");

    // aya's userspace HashMap covers BPF_MAP_TYPE_LRU_HASH as well.
    if prime {
        let mut execs: aya::maps::HashMap<_, u32, ExecInfo> =
            aya::maps::HashMap::try_from(bpf.map_mut("EXECS").expect("EXECS map"))
                .expect("execs");
        let cgfs = cgroup_map();
        let mut primed = 0u32;
        if let Ok(rd) = std::fs::read_dir("/proc") {
            for e in rd.flatten() {
                let name = e.file_name();
                let Some(pid) = name.to_str().and_then(|n| n.parse::<u32>().ok()) else { continue };
                let Ok(exe) = std::fs::read_link(format!("/proc/{pid}/exe")) else { continue };
                let exe = exe.to_string_lossy();
                let mut info = ExecInfo { exe: [0u8; EXE_LEN], cgroup_id: 0, inherited: 0, _pad: 0 };
                let b = exe.as_bytes();
                let n = b.len().min(EXE_LEN - 1);
                info.exe[..n].copy_from_slice(&b[..n]);
                // cgroup id is the inode of the process's cgroup directory.
                if let Ok(cg) = std::fs::read_to_string(format!("/proc/{pid}/cgroup")) {
                    if let Some(rel) = cg.lines().next().and_then(|l| l.rsplit("::").next()) {
                        let full = format!("/sys/fs/cgroup{rel}");
                        if let Some((ino, _)) = cgfs.iter().find(|(_, p)| **p == full) {
                            info.cgroup_id = *ino;
                        }
                    }
                }
                if execs.insert(pid, info, 0).is_ok() {
                    primed += 1;
                }
            }
        }
        println!("primed the exec cache from /proc: {primed} processes");
    }

    let cgroups_map: aya::maps::HashMap<_, u64, [u8; CGPATH_LEN]> =
        aya::maps::HashMap::try_from(bpf.take_map("CGROUPS").expect("CGROUPS map"))
            .expect("cgroups");
    let mut ring =
        RingBuf::try_from(bpf.take_map("EVENTS").expect("EVENTS map")).expect("ring buffer");

    // Drive the workloads in the background while draining events.
    let (dk, img) = (use_docker, image.clone());
    let worker = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        run_workloads(reps, dk, &img);
    });

    #[derive(Default)]
    struct Tally {
        total: u64,
        with_exe: u64,
        correct: u64,
        wrong: u64,
        inherited: u64,
        container_resolved: u64,
        resolved_from_kernel: u64,
        examples: Vec<String>,
    }
    let mut tally: HashMap<u16, Tally> = HashMap::new();
    let mut cg = cgroup_map();
    let mut other_conns = 0u64;
    let mut other_with_exe = 0u64;

    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut worker_done = false;
    while Instant::now() < deadline {
        let fd = ring.as_raw_fd();
        let mut pfd = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        unsafe { libc::poll(&mut pfd, 1, 100) };
        while let Some(item) = ring.next() {
            if item.len() < std::mem::size_of::<ConnEvent>() {
                continue;
            }
            let ev: ConnEvent =
                unsafe { std::ptr::read_unaligned(item.as_ptr() as *const ConnEvent) };
            let exe = String::from_utf8_lossy(&ev.exe)
                .trim_end_matches('\0')
                .to_string();
            let comm = String::from_utf8_lossy(&ev.comm).trim_end_matches('\0').to_string();

            let Some(case) = CASES.iter().find(|c| c.port == ev.dport) else {
                other_conns += 1;
                if ev.have_exe == 1 && !exe.is_empty() {
                    other_with_exe += 1;
                }
                continue;
            };
            let t = tally.entry(ev.dport).or_default();
            t.total += 1;
            if ev.have_exe == 1 && !exe.is_empty() {
                t.with_exe += 1;
                if case.expect_exe.is_empty() || exe.contains(case.expect_exe) {
                    t.correct += 1;
                } else {
                    t.wrong += 1;
                    if t.examples.len() < 5 {
                        t.examples.push(format!("expected *{}*, got {exe}", case.expect_exe));
                    }
                }
            }
            if ev.inherited == 1 {
                t.inherited += 1;
            }
            // Resolve the cgroup id; rescan once if it is new (a container that
            // started after we built the map).
            let mut path = cg.get(&ev.cgroup_id).cloned();
            if path.is_none() {
                cg = cgroup_map();
                path = cg.get(&ev.cgroup_id).cloned();
            }
            let mut from_kernel = false;
            if path.is_none() {
                // The cgroup directory is already gone (short-lived container);
                // use the path the kernel told us at cgroup_mkdir time.
                if let Ok(p) = cgroups_map.get(&ev.cgroup_id, 0) {
                    let sp = String::from_utf8_lossy(&p).trim_end_matches('\0').to_string();
                    if !sp.is_empty() {
                        path = Some(sp);
                        from_kernel = true;
                        t.resolved_from_kernel += 1;
                    }
                }
            }
            let _ = from_kernel;
            if let Some(p) = path.as_deref() {
                if container_id_from(p).is_some() {
                    t.container_resolved += 1;
                }
            }
            if verbose {
                println!(
                    "  :{} pid={} comm={comm} exe={exe} inherited={} cgroup={} ({})",
                    ev.dport, ev.tgid, ev.inherited, ev.cgroup_id,
                    path.as_deref().unwrap_or("unresolved")
                );
            }
        }
        if !worker_done && worker.is_finished() {
            worker_done = true;
            // Give late events a moment, then stop.
            std::thread::sleep(Duration::from_millis(500));
            break;
        }
    }
    let _ = worker.join();

    // Drain whatever is left.
    while let Some(item) = ring.next() {
        let _ = item;
    }

    let mut stats = [0u64; N_STATS as usize];
    if let Ok(s) = PerCpuArray::<_, u64>::try_from(bpf.take_map("STATS").unwrap()) {
        for i in 0..N_STATS {
            if let Ok(v) = s.get(&i, 0) {
                stats[i as usize] = v.iter().sum();
            }
        }
    }

    println!("\n=== per case ===");
    let (mut tot, mut att, mut wrong) = (0u64, 0u64, 0u64);
    for c in CASES {
        let t = tally.get(&c.port);
        let (n, w, ok, wr, inh, cont, fk) = t
            .map(|t| (t.total, t.with_exe, t.correct, t.wrong, t.inherited, t.container_resolved, t.resolved_from_kernel))
            .unwrap_or((0, 0, 0, 0, 0, 0, 0));
        if !c.preexisting {
            tot += n;
            att += w;
            wrong += wr;
        }
        let pct = if n > 0 { 100.0 * w as f64 / n as f64 } else { 0.0 };
        println!(
            "  :{} {:<28} conns={n:<4} with_exe={w:<4} ({pct:5.1}%) correct={ok:<4} wrong={wr} inherited={inh} container_resolved={cont} (from_kernel={fk}){}",
            c.port, c.name,
            if c.expect_container { "  <- container expected" } else { "" }
        );
        if let Some(t) = t {
            for e in &t.examples {
                println!("      {e}");
            }
        }
    }
    let rate = if tot > 0 { 100.0 * att as f64 / tot as f64 } else { 0.0 };
    println!("\nother connections on the box: {other_conns} ({other_with_exe} with an exe)");
    println!(
        "kernel counters: exec={} fork_inherited={} connect={} connect_without_exe={} exec_read_fail={}",
        stats[ST_EXEC as usize], stats[ST_FORK_INHERITED as usize],
        stats[ST_CONNECT as usize], stats[ST_CONNECT_NO_EXE as usize],
        stats[ST_EXEC_READ_FAIL as usize]
    );
    let pass = rate >= 99.0 && wrong == 0;
    println!(
        "S3_SUMMARY {{\"cases\":{},\"conns\":{tot},\"attributed\":{att},\"attributed_pct\":{rate:.2},\
\"wrong\":{wrong},\"other_conns\":{other_conns},\"other_with_exe\":{other_with_exe},\
\"exec\":{},\"fork_inherited\":{},\"connect_no_exe\":{},\"pass\":{pass}}}",
        CASES.len(),
        stats[ST_EXEC as usize],
        stats[ST_FORK_INHERITED as usize],
        stats[ST_CONNECT_NO_EXE as usize],
    );
}
