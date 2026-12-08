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
//!
//! The real capture now exists, in `ebpf_capture.rs`. `Source` at the bottom of
//! this file chooses between the two at startup and reports which one is live,
//! so the poller is the FALLBACK rather than the implementation. Everything
//! above `Source` is still only the poller and still claims no `ebpf-process`
//! behaviour.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Bounded read, for the same reason `health::read_proc` is bounded.
fn read_proc(path: &Path, limit: u64) -> std::io::Result<String> {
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
    read_one_at(Path::new("/proc"), pid)
}

fn read_one_at(root: &Path, pid: i64) -> Option<Proc> {
    let stat = read_proc(&root.join(pid.to_string()).join("stat"), 8192).ok()?;
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    let name = stat[open + 1..close].to_string();
    let after: Vec<&str> = stat[close + 2..].split_whitespace().collect();
    let ppid: i64 = after.get(1)?.parse().ok()?;

    // cmdline is NUL-separated. Capped: a command line can be enormous, and
    // normalization truncates at 64 KB anyway.
    let raw = read_proc(&root.join(pid.to_string()).join("cmdline"), 64 * 1024).unwrap_or_default();
    let args: Vec<String> = raw
        .split('\0')
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();

    let executable = std::fs::read_link(root.join(pid.to_string()).join("exe"))
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let uid = read_proc(&root.join(pid.to_string()).join("status"), 8192)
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
    scan_at(Path::new("/proc"))
}

fn scan_at(root: &Path) -> HashMap<i64, Proc> {
    let mut out = HashMap::new();
    let Ok(rd) = std::fs::read_dir(root) else { return out };
    for e in rd.flatten() {
        let Some(nm) = e.file_name().to_str().map(str::to_owned) else { continue };
        let Ok(pid) = nm.parse::<i64>() else { continue };
        if let Some(p) = read_one_at(root, pid) {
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
    proc_root: PathBuf,
}

impl Default for ProcessCapture {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcessCapture {
    pub fn new() -> Self {
        Self::with_root("/proc")
    }

    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self { seen: HashMap::new(), primed: false, proc_root: root.into() }
    }

    pub fn known(&self) -> usize {
        self.seen.len()
    }

    /// Prime from the current process table without emitting anything.
    pub fn prime(&mut self) {
        self.seen = scan_at(&self.proc_root);
        self.primed = true;
    }

    /// Diff against a fresh scan and return producer events.
    pub fn poll(&mut self, now_rfc3339: &str) -> Vec<Value> {
        let current = scan_at(&self.proc_root);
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

/// Which capture source is live.
///
/// The Agent prefers the kernel probes and falls back to the poller, because a
/// degraded capture that says so is better than a dead module — but the two are
/// NOT equivalent, and nothing here pretends they are: they report different
/// module ids, and `note()` states the fallback's limitation in the health
/// output where an operator will actually see it.
pub enum Source {
    #[cfg(feature = "ebpf")]
    Ebpf(Box<crate::ebpf_capture::EbpfCapture>),
    Poll(ProcessCapture),
}

impl Source {
    /// Try the probes, fall back to the poller. The second element is why the
    /// fallback happened, or `None` if the probes loaded.
    pub fn start() -> (Self, Option<String>) {
        #[cfg(feature = "ebpf")]
        {
            match crate::ebpf_capture::EbpfCapture::start() {
                Ok(c) => return (Source::Ebpf(Box::new(c)), None),
                Err(e) => {
                    let mut p = ProcessCapture::new();
                    p.prime();
                    return (Source::Poll(p), Some(e.to_string()));
                }
            }
        }
        #[cfg(not(feature = "ebpf"))]
        {
            let mut p = ProcessCapture::new();
            p.prime();
            (
                Source::Poll(p),
                Some("this build has no eBPF support compiled in (cargo feature \"ebpf\")".into()),
            )
        }
    }

    pub fn module_id(&self) -> &'static str {
        match self {
            #[cfg(feature = "ebpf")]
            Source::Ebpf(_) => crate::ebpf_capture::MODULE,
            Source::Poll(_) => "capture.process_poll",
        }
    }

    pub fn known(&self) -> usize {
        match self {
            #[cfg(feature = "ebpf")]
            Source::Ebpf(c) => c.known(),
            Source::Poll(c) => c.known(),
        }
    }

    pub fn poll(&mut self, now_rfc3339: &str) -> Vec<Value> {
        match self {
            #[cfg(feature = "ebpf")]
            Source::Ebpf(c) => c.poll(now_rfc3339),
            Source::Poll(c) => c.poll(now_rfc3339),
        }
    }

    /// Behaviour 8: samples the kernel dropped since the last poll. The poller
    /// has no equivalent — it does not drop samples, it misses them entirely,
    /// which is a different and worse thing that `note()` states.
    pub fn lost_since_last_poll(&mut self) -> u64 {
        match self {
            #[cfg(feature = "ebpf")]
            Source::Ebpf(c) => c.lost_since_last_poll(),
            Source::Poll(_) => 0,
        }
    }

    pub fn note(&self, fallback_reason: Option<&str>) -> String {
        match self {
            #[cfg(feature = "ebpf")]
            Source::Ebpf(c) => {
                let offs: Vec<String> =
                    c.offsets().iter().map(|(n, o)| format!("{n}={o}")).collect();
                format!(
                    "kernel tracepoints; offsets read from this kernel at startup ({})",
                    offs.join(" ")
                )
            }
            Source::Poll(_) => format!(
                "/proc poller — NOT ebpf-process: it MISSES processes that live \
                 under a poll interval. Reason the probes are not in use: {}",
                fallback_reason.unwrap_or("unknown")
            ),
        }
    }
}
