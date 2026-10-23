//! Runtime lifecycle — `03-agent/01-runtime/process-and-privileges`,
//! behaviours 1, 2, 4, 5, 7 and 8.
//!
//! Behaviour 3 (capability reduction) is deliberately NOT here: S10 measured
//! the keep-set and S11 closed the `CAP_NET_RAW` question, but dropping
//! capabilities requires running privileged in the first place and is a
//! packaging concern. Behaviour 6 (SIGHUP reload) needs `config.set`'s watcher
//! path, a later increment.

use std::fs::File;
use std::io::Read;
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Exit codes the spec names.
pub const EXIT_ALREADY_RUNNING: i32 = 3;
pub const EXIT_UNSUPPORTED_KERNEL: i32 = 4;
pub const EXIT_SHUTDOWN_HUNG: i32 = 5;
/// Behaviour 5: shutdown must complete within 5 s.
pub const SHUTDOWN_DEADLINE: Duration = Duration::from_secs(5);
/// Behaviour 2's minimum kernel.
pub const MIN_KERNEL: (u32, u32) = (5, 15);

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}
const LOCK_EX: i32 = 2;
const LOCK_NB: i32 = 4;

/// An exclusive lock held for the process's lifetime.
///
/// Held as an open file descriptor, NOT as the existence of a file: a pid file
/// that is only unlinked on clean exit leaves a crashed Agent looking like a
/// running one. `flock` is released by the kernel when the process dies,
/// however it dies.
#[derive(Debug)]
pub struct ProcessLock {
    _file: File,
    path: PathBuf,
}

impl ProcessLock {
    /// Behaviour 1: exclusive `flock`; if held, the caller exits 3.
    pub fn acquire(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        let file = File::options()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(path)
            .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
        let rc = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
        if rc != 0 {
            return Err("another symbiotd is running".to_string());
        }
        Ok(Self { _file: file, path: path.to_path_buf() })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Bounded read, consistent with `health::read_proc`.
fn read_bounded(path: &str, limit: u64) -> std::io::Result<String> {
    let f = File::open(path)?;
    let mut s = String::new();
    f.take(limit).read_to_string(&mut s)?;
    Ok(s)
}

/// Parse `5.15.0-53-generic` into `(5, 15)`.
pub fn parse_kernel(release: &str) -> Option<(u32, u32)> {
    let mut it = release.split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty());
    let maj = it.next()?.parse().ok()?;
    let min = it.next()?.parse().ok()?;
    Some((maj, min))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelVerdict {
    Ok { release: String },
    /// Behaviour 2: exit 4 with a one-line reason NAMING the requirement.
    TooOld { release: String, reason: String },
    NoBtf { reason: String },
}

/// Behaviour 2: kernel older than 5.15, or no `/sys/kernel/btf/vmlinux`.
pub fn check_kernel(release: &str, btf: &Path) -> KernelVerdict {
    match parse_kernel(release) {
        Some(v) if v < MIN_KERNEL => {
            return KernelVerdict::TooOld {
                release: release.to_string(),
                reason: format!(
                    "kernel {release} is older than the required {}.{}",
                    MIN_KERNEL.0, MIN_KERNEL.1
                ),
            };
        }
        None => {
            return KernelVerdict::TooOld {
                release: release.to_string(),
                reason: format!("cannot read a version from kernel release \"{release}\""),
            };
        }
        Some(_) => {}
    }
    if !btf.exists() {
        return KernelVerdict::NoBtf {
            reason: format!(
                "{} is missing, so eBPF CO-RE cannot work; a kernel built with \
                 CONFIG_DEBUG_INFO_BTF is required",
                btf.display()
            ),
        };
    }
    KernelVerdict::Ok { release: release.to_string() }
}

pub fn kernel_release() -> String {
    read_bounded("/proc/sys/kernel/osrelease", 256)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// Behaviour 4's stages, in order. Each logs start and duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Lock,
    KernelCheck,
    Config,
    Storage,
    Redactor,
    Pipeline,
    Executor,
    Modules,
    ToolApi,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Lock => "lock",
            Stage::KernelCheck => "kernel check",
            Stage::Config => "config",
            Stage::Storage => "storage",
            Stage::Redactor => "redactor",
            Stage::Pipeline => "pipeline",
            Stage::Executor => "executor",
            Stage::Modules => "modules",
            Stage::ToolApi => "tool API",
        }
    }
}

/// The order behaviour 4 specifies.
pub const STARTUP_ORDER: [Stage; 9] = [
    Stage::Lock, Stage::KernelCheck, Stage::Config, Stage::Storage, Stage::Redactor,
    Stage::Pipeline, Stage::Executor, Stage::Modules, Stage::ToolApi,
];

/// Behaviour 5: shutdown runs in REVERSE order.
pub fn shutdown_order() -> Vec<Stage> {
    let mut v = STARTUP_ORDER.to_vec();
    v.reverse();
    v
}

/// Records each stage's duration, so behaviour 4's "logs start and duration" is
/// a thing that can be asserted rather than a side effect of logging.
#[derive(Default)]
pub struct StageLog {
    pub entries: Vec<(Stage, Duration)>,
}

impl StageLog {
    pub fn run<T>(&mut self, stage: Stage, f: impl FnOnce() -> T) -> T {
        let t = Instant::now();
        let out = f();
        let d = t.elapsed();
        eprintln!("symbiotd: {} ok in {:?}", stage.name(), d);
        self.entries.push((stage, d));
        out
    }

    pub fn order(&self) -> Vec<Stage> {
        self.entries.iter().map(|(s, _)| *s).collect()
    }
}

/// Behaviour 7: notify systemd, and only once the socket is listening.
///
/// `READY=1` sent before the socket is up would make systemd consider the unit
/// started while a client connecting immediately would be refused — which is
/// exactly what an `After=` dependency is supposed to prevent.
pub fn sd_notify(state: &str) -> bool {
    let Ok(path) = std::env::var("NOTIFY_SOCKET") else { return false };
    if path.is_empty() {
        return false;
    }
    use std::os::unix::net::UnixDatagram;
    // A leading '@' means an abstract socket, which Rust renders as a NUL byte.
    let target = if let Some(rest) = path.strip_prefix('@') {
        format!("\0{rest}")
    } else {
        path
    };
    match UnixDatagram::unbound() {
        Ok(s) => s.send_to(state.as_bytes(), target).is_ok(),
        Err(_) => false,
    }
}

/// Behaviour 7: `WATCHDOG=1` every half of `WatchdogSec`.
pub fn watchdog_interval() -> Option<Duration> {
    let usec: u64 = std::env::var("WATCHDOG_USEC").ok()?.parse().ok()?;
    if usec == 0 {
        return None;
    }
    Some(Duration::from_micros(usec / 2))
}

/// Behaviour 8: the `agent/start` producer event.
pub fn start_event(version: &str, kernel: &str, now: &str) -> serde_json::Value {
    serde_json::json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "agent", "type": "start",
                  "action": "start", "outcome": "success", "module": "runtime"},
        "symbiot": {"agent": {"version": version, "kernel": kernel, "uptime_s": 0}}
    })
}

/// Behaviour 8: the `agent/end` producer event, carrying uptime.
pub fn end_event(version: &str, kernel: &str, uptime: Duration, now: &str) -> serde_json::Value {
    serde_json::json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "agent", "type": "end",
                  "action": "stop", "outcome": "success", "module": "runtime"},
        "symbiot": {"agent": {"version": version, "kernel": kernel,
                              "uptime_s": uptime.as_secs()}}
    })
}
