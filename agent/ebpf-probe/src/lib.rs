//! Loader for the `ebpf-process` probes.
//!
//! Separate from `symbiotd` on purpose. `symbiotd` links SQLCipher, whose C is
//! compiled against the host's glibc headers and pins the binary to glibc 2.38;
//! this crate has no C dependencies, so it builds for
//! `x86_64-unknown-linux-musl` and runs on any kernel-5.15+ machine. That is
//! what makes the probes testable in a Debian 12 guest, which is the only place
//! available here with root.

use aya::maps::{Array, MapData, PerCpuArray, RingBuf};
use aya::programs::TracePoint;
use aya::{Ebpf, EbpfError};
use std::io::Read;
use symbiotd_common::*;

/// SAFETY: every field of these structs is a plain integer or a fixed-size byte
/// array, so any bit pattern is a valid value and reading the kernel's bytes as
/// the struct cannot produce an invalid Rust value.
unsafe impl aya::Pod for ProcEventPod {}

/// A transparent wrapper, because `Pod` cannot be implemented for a type from
/// another crate without one.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct ProcEventPod(pub ProcEvent);

/// Read a NUL-terminated byte array as a string, stopping at the first NUL.
pub fn cstr(b: &[u8]) -> String {
    let end = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).into_owned()
}

/// Read the filled argument slots the kernel captured.
pub fn argv(slots: &[[u8; ARG_SLOT]; ARG_SLOTS], len: u32) -> Vec<String> {
    let n = (len as usize).min(ARG_SLOTS);
    slots[..n].iter().map(|s| cstr(s)).filter(|s| !s.is_empty()).collect()
}

/// The BPF object, embedded at build time.
///
/// Embedded rather than loaded from a path so the running Agent cannot be
/// pointed at a different object than the one it was built with — the probes
/// and the structs they write must come from the same compilation, because the
/// layout is a contract between them.
/// `include_bytes_aligned!`, never `include_bytes!`. The `object` crate parses
/// the ELF header by casting the slice, so it REQUIRES 8-byte alignment and
/// returns "error parsing ELF data" for a misaligned one. `include_bytes!`
/// guarantees no alignment at all: with it, this exact object landed at an odd
/// offset in the binary and every load failed with that error while the same
/// bytes read from disk with `fs::read` (heap-aligned) loaded fine. The failure
/// blames the object, which is the wrong place to look.
pub static OBJECT: &[u8] = aya::include_bytes_aligned!(env!("SYMBIOTD_EBPF_OBJ"));

#[derive(Debug)]
pub enum ProbeError {
    Ebpf(String),
    /// A tracepoint's `format` file could not be read or did not name the field.
    Offset { tracepoint: String, field: String },
    Io(String),
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProbeError::Ebpf(m) => write!(f, "eBPF: {m}"),
            ProbeError::Offset { tracepoint, field } => write!(
                f,
                "cannot find field \"{field}\" in {tracepoint}'s format — \
                 this kernel lays the tracepoint out differently"
            ),
            ProbeError::Io(m) => write!(f, "{m}"),
        }
    }
}

impl From<EbpfError> for ProbeError {
    fn from(e: EbpfError) -> Self {
        ProbeError::Ebpf(e.to_string())
    }
}

impl From<aya::programs::ProgramError> for ProbeError {
    fn from(e: aya::programs::ProgramError) -> Self {
        ProbeError::Ebpf(e.to_string())
    }
}

/// Read a tracepoint field's byte offset from
/// `/sys/kernel/tracing/events/<cat>/<name>/format`.
///
/// This exists because the offsets MOVE between kernels: S3 measured
/// `sched_process_fork`'s `parent_pid` at 12 on 7.0 and 24 on 5.15. A probe
/// with the numbers compiled in reads the wrong field on half the supported
/// kernels, and does so silently — the wrong pid is still a pid.
pub fn field_offset(category: &str, name: &str, field: &str) -> Result<u64, ProbeError> {
    for base in ["/sys/kernel/tracing", "/sys/kernel/debug/tracing"] {
        let path = format!("{base}/events/{category}/{name}/format");
        let Ok(f) = std::fs::File::open(&path) else { continue };
        let mut text = String::new();
        // Bounded: a format file is a few KB, and an unbounded read of anything
        // under /sys is the mistake that cost this project two reboots.
        if f.take(256 * 1024).read_to_string(&mut text).is_err() {
            continue;
        }
        for line in text.lines() {
            let line = line.trim();
            if !line.starts_with("field:") {
                continue;
            }
            // field:const char * filename; offset:8; size:8; signed:0;
            let names_this_field = line
                .split(';')
                .next()
                .map(|decl| {
                    decl.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .last()
                        .map(|w| w == field)
                        .unwrap_or(false)
                        || decl.ends_with(field)
                })
                .unwrap_or(false);
            if !names_this_field {
                continue;
            }
            if let Some(off) = line
                .split(';')
                .find_map(|p| p.trim().strip_prefix("offset:"))
                .and_then(|v| v.trim().parse::<u64>().ok())
            {
                return Ok(off);
            }
        }
    }
    Err(ProbeError::Offset {
        tracepoint: format!("{category}/{name}"),
        field: field.to_string(),
    })
}

/// Which tracepoint each program attaches to.
pub const ATTACHMENTS: [(&str, &str, &str); 4] = [
    ("sys_enter_execve", "syscalls", "sys_enter_execve"),
    ("sched_process_exec", "sched", "sched_process_exec"),
    ("sched_process_fork", "sched", "sched_process_fork"),
    ("sched_process_exit", "sched", "sched_process_exit"),
];

pub struct Probes {
    pub ebpf: Ebpf,
    pub offsets: Vec<(&'static str, u64)>,
}

/// Load the object, publish the tracepoint offsets, then attach.
///
/// The offsets are written BEFORE attaching. A program that starts firing
/// before its CFG array is populated reads offset 0 and ships nonsense, and
/// nonsense that looks like data is worse than a gap.
pub fn load() -> Result<Probes, ProbeError> {
    let mut ebpf = Ebpf::load(OBJECT)?;

    let wanted: [(&'static str, u32, &str, &str, &str); 4] = [
        ("exec.filename", CFG_EXEC_FILENAME_OFF, "sched", "sched_process_exec", "filename"),
        ("fork.parent_pid", CFG_FORK_PARENT_PID_OFF, "sched", "sched_process_fork", "parent_pid"),
        ("fork.child_pid", CFG_FORK_CHILD_PID_OFF, "sched", "sched_process_fork", "child_pid"),
        ("exit.pid", CFG_EXIT_PID_OFF, "sched", "sched_process_exit", "pid"),
    ];

    let mut offsets = Vec::new();
    {
        let map = ebpf
            .map_mut("CFG")
            .ok_or_else(|| ProbeError::Ebpf("no CFG map in the object".into()))?;
        let mut cfg: Array<&mut MapData, u64> =
            Array::try_from(map).map_err(|e| ProbeError::Ebpf(e.to_string()))?;
        for (label, slot, cat, tp, field) in wanted {
            let off = field_offset(cat, tp, field)?;
            cfg.set(slot, off, 0)
                .map_err(|e| ProbeError::Ebpf(e.to_string()))?;
            offsets.push((label, off));
        }
    }

    for (prog, category, name) in ATTACHMENTS {
        let p: &mut TracePoint = ebpf
            .program_mut(prog)
            .ok_or_else(|| ProbeError::Ebpf(format!("no program {prog} in the object")))?
            .try_into()
            .map_err(|e: aya::programs::ProgramError| ProbeError::Ebpf(e.to_string()))?;
        p.load()?;
        p.attach(category, name)?;
    }

    Ok(Probes { ebpf, offsets })
}

impl Probes {
    pub fn events(&mut self) -> Result<RingBuf<&mut MapData>, ProbeError> {
        let map = self
            .ebpf
            .map_mut("EVENTS")
            .ok_or_else(|| ProbeError::Ebpf("no EVENTS map".into()))?;
        RingBuf::try_from(map).map_err(|e| ProbeError::Ebpf(e.to_string()))
    }

    /// Take the ring buffer OUT of the `Ebpf`, so a long-running caller can
    /// hold it across polls.
    ///
    /// `events()` borrows the map, which ties the `RingBuf` to the borrow and
    /// makes it impossible to store beside the `Probes` it came from. Taking it
    /// hands over an owned `MapData` instead. It can only be taken once, which
    /// is correct: two readers of one ring buffer would each see half the
    /// events and neither would know it.
    pub fn take_events(&mut self) -> Result<RingBuf<MapData>, ProbeError> {
        let map = self
            .ebpf
            .take_map("EVENTS")
            .ok_or_else(|| ProbeError::Ebpf("no EVENTS map (already taken?)".into()))?;
        RingBuf::try_from(map).map_err(|e| ProbeError::Ebpf(e.to_string()))
    }

    /// Per-CPU counters, summed. Behaviour 8's lost-sample count is `ST_RINGBUF_FULL`.
    pub fn stats(&mut self) -> Result<Vec<u64>, ProbeError> {
        let map = self
            .ebpf
            .map_mut("STATS")
            .ok_or_else(|| ProbeError::Ebpf("no STATS map".into()))?;
        let arr: PerCpuArray<&mut MapData, u64> =
            PerCpuArray::try_from(map).map_err(|e| ProbeError::Ebpf(e.to_string()))?;
        let mut out = Vec::with_capacity(N_STATS as usize);
        for slot in 0..N_STATS {
            let per_cpu = arr.get(&slot, 0).map_err(|e| ProbeError::Ebpf(e.to_string()))?;
            out.push(per_cpu.iter().sum());
        }
        Ok(out)
    }
}

/// Behaviour 4: the lineage table, rebuilt from `/proc` at startup.
///
/// The spec says "an in-memory table rebuilt from `/proc` at startup", and the
/// reason is S3's: processes that exec'd before the probes attached are
/// invisible to them, so without this every pre-existing process has an empty
/// ancestry. S3 measured that priming took attribution from 0% to 100% for the
/// common case, which is every restart.
pub fn prime_lineage() -> std::collections::HashMap<u32, (u32, String)> {
    let mut out = std::collections::HashMap::new();
    let Ok(rd) = std::fs::read_dir("/proc") else { return out };
    for e in rd.flatten() {
        let Some(name) = e.file_name().to_str().map(str::to_owned) else { continue };
        let Ok(pid) = name.parse::<u32>() else { continue };
        let Ok(f) = std::fs::File::open(format!("/proc/{pid}/stat")) else { continue };
        let mut text = String::new();
        if f.take(8192).read_to_string(&mut text).is_err() {
            continue;
        }
        let Some(open) = text.find('(') else { continue };
        let Some(close) = text.rfind(')') else { continue };
        let comm = text[open + 1..close].to_string();
        let after: Vec<&str> = text[close + 2..].split_whitespace().collect();
        let ppid = after.get(1).and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
        out.insert(pid, (ppid, comm));
    }
    out
}

/// Behaviour 4: names from the oldest known ancestor to the process, max 16.
pub fn lineage(
    table: &std::collections::HashMap<u32, (u32, String)>,
    pid: u32,
) -> Vec<String> {
    let mut chain = Vec::new();
    let mut cur = pid;
    // Bounded by LINEAGE_MAX, and also by having seen the pid before: a cycle
    // in /proc parentage should not hang the Agent.
    let mut seen = std::collections::HashSet::new();
    while chain.len() < LINEAGE_MAX {
        let Some((ppid, comm)) = table.get(&cur) else { break };
        if !seen.insert(cur) {
            break;
        }
        chain.push(comm.clone());
        if *ppid == 0 || *ppid == cur {
            break;
        }
        cur = *ppid;
    }
    chain.reverse(); // oldest ancestor first, as the spec states
    chain
}
