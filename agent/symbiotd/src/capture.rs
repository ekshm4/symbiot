//! Process capture.
//!
//! **This is NOT `03-agent/02-capture-core/ebpf-process`.** That spec requires
//! eBPF (`exec`/`exit` tracepoints, lineage, args through the redactor) and is
//! what spikes S1 and S3 proved — both of which needed root and ran inside
//! throwaway guests. Nothing here loads eBPF, needs root, or claims any
//! `ebpf-process` behaviour.
//!
//! What this is: a `/proc` poller that produces `process/start` and
//! `process/end` events in the same contract shape, so the rest of the
//! pipeline, the tool API and the App can be built and run end to end on a
//! developer machine. S3 established exactly why this is not a substitute —
//! `/proc` is too late to attribute a short-lived process, and a
//! `docker run --rm` is gone before userspace can stat it. A poller MISSES
//! those, which is the whole reason the real capture is in the kernel.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;

/// Bounded read, for the same reason `health::read_proc` is bounded.
fn read_proc(path: &str, limit: u64) -> std::io::Result<String> {
    let f = std::fs::File::open(path)?;
    let mut s = String::new();
    f.take(limit).read_to_string(&mut s)?;
    Ok(s)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc {
    pub pid: i64,
    pub ppid: i64,
    pub name: String,
    pub executable: String,
    pub args: Vec<String>,
    pub uid: u32,
}

/// Read one process, or None if it vanished mid-read — which is the common case
/// and not an error.
pub fn read_one(pid: i64) -> Option<Proc> {
    let stat = read_proc(&format!("/proc/{pid}/stat"), 8192).ok()?;
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    let name = stat[open + 1..close].to_string();
    let after: Vec<&str> = stat[close + 2..].split_whitespace().collect();
    let ppid: i64 = after.get(1)?.parse().ok()?;

    // cmdline is NUL-separated. Capped: a command line can be enormous, and
    // normalization truncates at 64 KB anyway.
    let raw = read_proc(&format!("/proc/{pid}/cmdline"), 64 * 1024).unwrap_or_default();
    let args: Vec<String> = raw
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    let executable = std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let uid = read_proc(&format!("/proc/{pid}/status"), 8192)
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Uid:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0);

    Some(Proc { pid, ppid, name, executable, args, uid })
}

/// Every pid currently in `/proc`.
pub fn scan() -> HashMap<i64, Proc> {
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc") else { return out };
    for e in rd.flatten() {
        let Some(nm) = e.file_name().to_str().map(str::to_owned) else { continue };
        let Ok(pid) = nm.parse::<i64>() else { continue };
        if let Some(p) = read_one(pid) {
            out.insert(pid, p);
        }
    }
    out
}

/// Diff two scans into producer events.
///
/// Producer events carry only what the producer knows; `event.id`,
/// `event.sequence`, `agent.*`, `host.*` and `schema.*` are the normalizer's
/// job (normalization behaviour 2).
pub struct ProcessCapture {
    seen: HashMap<i64, Proc>,
    /// Behaviour note: the FIRST scan is a baseline, not a burst of starts.
    /// Emitting one `process/start` per already-running process would tell the
    /// user a hundred programs just launched, which is false.
    primed: bool,
}

impl Default for ProcessCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessCapture {
    pub fn new() -> Self {
        Self { seen: HashMap::new(), primed: false }
    }

    pub fn known(&self) -> usize {
        self.seen.len()
    }

    /// Prime from the current process table without emitting anything.
    pub fn prime(&mut self) {
        self.seen = scan();
        self.primed = true;
    }

    /// Diff against a fresh scan and return producer events.
    pub fn poll(&mut self, now_rfc3339: &str) -> Vec<Value> {
        let current = scan();
        if !self.primed {
            self.seen = current;
            self.primed = true;
            return Vec::new();
        }
        let mut out = Vec::new();

        for (pid, p) in &current {
            if !self.seen.contains_key(pid) {
                out.push(start_event(p, now_rfc3339));
            }
        }
        for (pid, p) in &self.seen {
            if !current.contains_key(pid) {
                out.push(end_event(p, now_rfc3339));
            }
        }
        self.seen = current;
        out
    }
}

pub fn start_event(p: &Proc, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "process", "type": "start",
                  "action": "exec", "outcome": "success",
                  "module": "capture.process_poll"},
        "process": {"pid": p.pid, "ppid": p.ppid, "name": p.name,
                    "executable": p.executable, "args": p.args},
        "user": {"id": p.uid}
    })
}

pub fn end_event(p: &Proc, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "process", "type": "end",
                  "action": "exit", "outcome": "unknown",
                  "module": "capture.process_poll"},
        "process": {"pid": p.pid, "ppid": p.ppid, "name": p.name,
                    "executable": p.executable},
        "user": {"id": p.uid}
    })
}
