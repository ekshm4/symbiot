//! The process tree from `/proc` — what `system_map.get_process_tree` answers.
//!
//! The Services Tree screen was built, tested and then shown an empty list,
//! because the tool it reads did not exist. Same shape of hole as the Globe's:
//! a finished view fed by nothing. This is the smallest honest filler.
//!
//! Three things it deliberately does NOT do, each because the alternative
//! would be inventing a number:
//!
//!   * **CPU is the lifetime average, not an instantaneous sample.**
//!     `(utime + stime) / (uptime - starttime)` is exactly what `ps`'s `%CPU`
//!     column reports. An instantaneous figure needs two samples a known
//!     interval apart; one read cannot produce it, and a single read dressed
//!     up as "now" would be a lie about a number the user may act on.
//!   * **No command line in the description.** `/proc/<pid>/cmdline` carries
//!     secrets often enough (`--password=`, a token in an argv) that putting
//!     it on a screen and over the socket is not worth the extra detail. The
//!     description is the scheduler state and the thread count, both facts.
//!   * **No alerts.** `alert` is always absent. There is no detector in v1,
//!     and a tree that marked something "⚠ ANOMALY" on a guess would teach
//!     the user to distrust the one marking that is supposed to matter.
//!
//! P1 local-first: every byte here comes from this machine's own `/proc`.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;

/// One process, as read from `/proc/<pid>/stat`.
#[derive(Debug, Clone, PartialEq)]
pub struct Proc {
    pub pid: u32,
    pub ppid: u32,
    /// `comm` — the kernel's 15-char name, with its parentheses stripped.
    pub name: String,
    /// The single-letter scheduler state (`R`, `S`, `D`, `Z`, `T`, `I`).
    pub state: char,
    pub threads: u32,
    /// utime + stime, in clock ticks.
    pub cpu_ticks: u64,
    /// Ticks since boot when the process started.
    pub start_ticks: u64,
}

/// Parse one `/proc/<pid>/stat` line.
///
/// Fields are 1-indexed in `proc(5)`. The parse cannot be a plain
/// `split_whitespace().nth(n)`: field 2 is `comm` **in parentheses** and a
/// program may legally have a space or a `)` in its name — `(Web Content)` on
/// any Firefox, and a renamed thread can be worse. So the split starts after
/// the LAST `)`, which is the only unambiguous anchor.
pub fn parse_stat(line: &str) -> Option<Proc> {
    let open = line.find('(')?;
    let close = line.rfind(')')?;
    if close < open {
        return None;
    }
    let pid: u32 = line[..open].trim().parse().ok()?;
    let name = line[open + 1..close].to_string();

    // Fields from 3 (state) onward, so index 0 here is field 3.
    let f: Vec<&str> = line[close + 1..].split_whitespace().collect();
    let at = |i: usize| f.get(i).copied().unwrap_or("");
    Some(Proc {
        pid,
        name,
        state: at(0).chars().next()?,
        ppid: at(1).parse().ok()?,
        threads: at(17).parse().unwrap_or(1),
        cpu_ticks: at(11).parse::<u64>().unwrap_or(0) + at(12).parse::<u64>().unwrap_or(0),
        start_ticks: at(19).parse().unwrap_or(0),
    })
}

/// Every process this user can see, plus the machine's uptime in ticks.
///
/// A pid that disappears between the directory listing and the read is
/// skipped, not an error: a process exiting while it is being enumerated is
/// the normal case, not a fault.
#[derive(Debug)]
pub struct ScanReport {
    pub processes: Vec<Proc>,
    pub uptime_ticks: u64,
    pub complete: bool,
    pub skipped_unreadable: u64,
}

/// A single completed procfs enumeration. Processes that exit during the scan
/// are normal churn; permission, parse, directory and uptime failures mark the
/// snapshot incomplete so callers never turn a partial tree into a clean one.
pub fn scan_report(proc_root: &Path, ticks_per_sec: u64) -> ScanReport {
    let mut procs = Vec::new();
    let mut complete = true;
    let mut skipped_unreadable = 0;
    let entries = match std::fs::read_dir(proc_root) {
        Ok(entries) => entries,
        Err(_) => return ScanReport { processes: procs, uptime_ticks: 0, complete: false, skipped_unreadable: 1 },
    };
    for entry in entries {
        let e = match entry {
            Ok(e) => e,
            Err(_) => { complete = false; skipped_unreadable += 1; continue; }
        };
        let name = e.file_name();
        let Some(s) = name.to_str() else { continue };
        if !s.bytes().all(|b| b.is_ascii_digit()) { continue; }
        match std::fs::read_to_string(e.path().join("stat")) {
            Ok(line) => match parse_stat(&line) {
                Some(p) => procs.push(p),
                None => { complete = false; skipped_unreadable += 1; }
            },
            // Exiting between readdir and stat is expected and does not make
            // the completed inventory incomplete.
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => { complete = false; skipped_unreadable += 1; }
        }
    }
    let uptime_ticks = match std::fs::read_to_string(proc_root.join("uptime"))
        .ok().and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok()) {
        Some(secs) => (secs * ticks_per_sec as f64) as u64,
        None => { complete = false; skipped_unreadable += 1; 0 }
    };
    procs.sort_by_key(|p| p.pid);
    ScanReport { processes: procs, uptime_ticks, complete, skipped_unreadable }
}

pub fn scan(proc_root: &Path, ticks_per_sec: u64) -> (Vec<Proc>, u64) {
    let r = scan_report(proc_root, ticks_per_sec);
    (r.processes, r.uptime_ticks)
}

/// `ps`'s `%CPU`: the share of its own lifetime the process spent on a CPU.
///
/// Returns 0.0 rather than dividing by zero for a process that started this
/// tick — a brand-new process has no lifetime to average over yet, and a
/// made-up spike on the newest row is the opposite of useful.
pub fn cpu_percent(p: &Proc, uptime_ticks: u64, ticks_per_sec: u64) -> f64 {
    let lifetime = uptime_ticks.saturating_sub(p.start_ticks);
    if lifetime == 0 || ticks_per_sec == 0 {
        return 0.0;
    }
    let pct = (p.cpu_ticks as f64 / lifetime as f64) * 100.0;
    // One decimal, because the view renders one. Rounding here keeps the
    // socket's answer and the screen's number the same value.
    (pct * 10.0).round() / 10.0
}

/// The scheduler state spelled out, since `S` means nothing to the person
/// reading the screen. `proc(5)` table, trimmed to the states a desktop sees.
fn state_word(c: char) -> &'static str {
    match c {
        'R' => "running",
        'S' => "sleeping",
        'D' => "waiting on disk",
        'Z' => "zombie",
        'T' | 't' => "stopped",
        'I' => "idle",
        _ => "unknown state",
    }
}

/// Build the forest. A node whose parent is not in the list becomes a root:
/// that happens for pid 1 (ppid 0) and for anything whose parent exited
/// between the two reads, and dropping it would hide a live process.
///
/// Children are ordered by pid, so two calls a second apart produce the same
/// tree in the same order and the screen does not reshuffle under the cursor.
pub fn forest(procs: &[Proc], uptime_ticks: u64, ticks_per_sec: u64) -> Vec<Value> {
    let known: HashMap<u32, &Proc> = procs.iter().map(|p| (p.pid, p)).collect();
    let mut kids: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut roots: Vec<u32> = Vec::new();

    for p in procs {
        // `p.ppid == p.pid` cannot happen on Linux, but a self-parent would
        // make the recursion below run forever, so it is treated as a root.
        if p.ppid != p.pid && known.contains_key(&p.ppid) {
            kids.entry(p.ppid).or_default().push(p.pid);
        } else {
            roots.push(p.pid);
        }
    }
    for v in kids.values_mut() {
        v.sort_unstable();
    }
    roots.sort_unstable();

    fn node(
        pid: u32,
        known: &HashMap<u32, &Proc>,
        kids: &HashMap<u32, Vec<u32>>,
        uptime_ticks: u64,
        ticks_per_sec: u64,
        depth: usize,
    ) -> Value {
        let p = known[&pid];
        // A depth cap, not because Linux nests that deep, but because this
        // recursion walks data read from the filesystem and a cycle in that
        // data must not take the daemon down with a stack overflow.
        let children: Vec<Value> = if depth >= 64 {
            Vec::new()
        } else {
            kids.get(&pid)
                .map(|cs| {
                    cs.iter()
                        .map(|c| node(*c, known, kids, uptime_ticks, ticks_per_sec, depth + 1))
                        .collect()
                })
                .unwrap_or_default()
        };
        let threads = if p.threads == 1 { "1 thread".to_string() } else { format!("{} threads", p.threads) };
        json!({
            "pid": p.pid,
            "name": p.name,
            "description": format!("{} · {}", state_word(p.state), threads),
            "cpu_percent": cpu_percent(p, uptime_ticks, ticks_per_sec),
            "children": children,
        })
    }

    roots
        .iter()
        .map(|r| node(*r, &known, &kids, uptime_ticks, ticks_per_sec, 0))
        .collect()
}

/// `sysconf(_SC_CLK_TCK)`. It is 100 on every Linux this ships on; hardcoding
/// it avoids a libc call for a constant, and `scan` takes it as an argument so
/// a test can pin it rather than inherit the host's.
pub const TICKS_PER_SEC: u64 = 100;

/// The whole answer, ready for `ok(id, ...)`.
pub fn tree(proc_root: &Path) -> Value {
    let ticks=ticks_per_second();
    let scan=scan_report(proc_root, ticks);
    let (procs, uptime) = (&scan.processes, scan.uptime_ticks);
    let mut items=forest(procs,uptime,ticks);
    fn decorate(nodes:&mut [Value],root:&Path){for node in nodes {let pid=node["pid"].as_u64().unwrap_or(0) as u32;let identity=crate::identity::read(root,pid);if let Some(fields)=identity.as_object(){for(k,v)in fields {node[k]=v.clone();}}if let Some(kids)=node["children"].as_array_mut(){decorate(kids,root);}}}
    decorate(&mut items,proc_root);
    json!({
        "items": items,
        "process_count": procs.len(),
        "complete": scan.complete,
        "skipped_unreadable": scan.skipped_unreadable,
        "observed_at": crate::normalize::now_rfc3339(),
        // Named so no caller mistakes the figure for a live sample. The App
        // shows it as a footnote; without it, "0.4%" reads as "right now".
        "cpu_basis": "lifetime_average",
    })
}

/// Read the host's clock frequency instead of assuming 100 ticks per second.
pub fn ticks_per_second()->u64 {extern "C"{fn sysconf(name:i32)->i64;}let n=unsafe{sysconf(2)};if n>0{n as u64}else{TICKS_PER_SEC}}
