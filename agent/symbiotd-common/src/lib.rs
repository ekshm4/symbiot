//! Types shared by the `ebpf-process` probes and the loader.
//!
//! `#![no_std]` because the same structs are compiled into the BPF object.
//! Every struct is `repr(C)`: the kernel side writes it and userspace reads the
//! bytes, so the layout is a contract between two separately compiled programs.
#![no_std]

/// Longest executable path kept per process.
pub const EXE_LEN: usize = 128;
/// `ebpf-process` behaviour 5: "Arguments longer than 4 KB total are
/// truncated". The kernel-side buffer is exactly that, and the truncation
/// happens where the limit is rather than later in userspace, which would mean
/// carrying bytes already decided against.
///
/// It is stored as FIXED SLOTS, not packed NUL-separated text, and that shape
/// is forced by the verifier. Writing into `buf[off..off + 256]` for a runtime
/// `off` leaves a panic path the compiler cannot prove away — a BPF object with
/// a panic path does not load. Indexing `slots[i]` for a loop counter bounded
/// by a constant is provable, so the layout follows what can be verified.
pub const ARG_SLOT: usize = 256;
pub const ARG_SLOTS: usize = 16;
pub const ARGS_LEN: usize = ARG_SLOT * ARG_SLOTS;
/// Behaviour 4: "max 16" names in the lineage.
pub const LINEAGE_MAX: usize = 16;
pub const COMM_LEN: usize = 16;

/// Tracepoint field offsets, read from
/// `/sys/kernel/tracing/events/.../format` by userspace and passed in.
///
/// S3 found these MOVE between kernels — on 7.0 `sched_process_fork` uses
/// `__data_loc` for the comm fields (parent_pid @12), while on 5.15 the comms
/// are inline `char[16]` (parent_pid @24). Hardcoding them produces a probe
/// that reads the wrong field on half the supported kernels, silently.
pub const CFG_EXEC_FILENAME_OFF: u32 = 0;
pub const CFG_FORK_PARENT_PID_OFF: u32 = 1;
pub const CFG_FORK_CHILD_PID_OFF: u32 = 2;
pub const CFG_EXIT_PID_OFF: u32 = 3;
pub const N_CFG: u32 = 4;

/// Per-CPU counters, summed in userspace.
pub const ST_EXEC: u32 = 0;
pub const ST_FORK: u32 = 1;
pub const ST_EXIT: u32 = 2;
/// Behaviour 8: ring buffer overflow.
pub const ST_RINGBUF_FULL: u32 = 3;
pub const ST_ARGS_TRUNCATED: u32 = 4;
pub const ST_EXEC_READ_FAIL: u32 = 5;
pub const N_STATS: u32 = 6;

/// What kind of event this is. Kept as a `u32` rather than an enum so the
/// kernel side needs no discriminant guarantees.
pub const EV_START: u32 = 1;
pub const EV_END: u32 = 2;

/// What we know about a process, captured at exec and inherited across fork.
///
/// Behaviour 4's lineage table needs a parent chain, so `ppid` is kept here as
/// well as in the event: a process that exits has already lost its entry in
/// `/proc`, and the chain has to be walkable from what the kernel told us.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcInfo {
    pub exe: [u8; EXE_LEN],
    pub comm: [u8; COMM_LEN],
    pub ppid: u32,
    pub uid: u32,
    pub cgroup_id: u64,
    /// 1 if this came from a fork rather than this pid's own exec.
    pub inherited: u32,
    pub _pad: u32,
}

/// One process lifecycle event, as the kernel ships it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcEvent {
    /// `EV_START` or `EV_END`.
    pub kind: u32,
    pub pid: u32,
    pub ppid: u32,
    pub uid: u32,
    pub ts_ns: u64,
    pub cgroup_id: u64,
    /// Behaviour 3: the exit code, meaningful only for `EV_END`.
    pub exit_code: i32,
    /// Behaviour 3: the signal that killed it, or 0. Non-zero means
    /// `event.outcome: failure` and a `signal:<name>` tag.
    pub signal: u32,
    /// How many argument slots are filled.
    pub args_len: u32,
    /// Behaviour 5: 1 when the arguments did not fit.
    pub args_truncated: u32,
    pub comm: [u8; COMM_LEN],
    pub exe: [u8; EXE_LEN],
    /// argv, one NUL-terminated string per `ARG_SLOT`-byte slot.
    pub args: [[u8; ARG_SLOT]; ARG_SLOTS],
}

#[cfg(feature = "user")]
mod user {
    use super::*;

    /// SAFETY: every field is a plain integer or a fixed-size byte array, so
    /// any bit pattern is a valid value and reading the kernel's bytes as this
    /// struct cannot produce an invalid Rust value.
    unsafe impl aya::Pod for ProcEvent {}
    unsafe impl aya::Pod for ProcInfo {}

    /// Read a NUL-terminated byte array as a string, stopping at the first NUL.
    pub fn cstr(b: &[u8]) -> String {
        let end = b.iter().position(|c| *c == 0).unwrap_or(b.len());
        String::from_utf8_lossy(&b[..end]).into_owned()
    }

    /// Read the filled argument slots the kernel captured.
    pub fn argv(slots: &[[u8; ARG_SLOT]; ARG_SLOTS], len: u32) -> Vec<String> {
        let n = (len as usize).min(ARG_SLOTS);
        slots[..n]
            .iter()
            .map(|s| cstr(s))
            .filter(|s| !s.is_empty())
            .collect()
    }
}

#[cfg(feature = "user")]
pub use user::{argv, cstr};
