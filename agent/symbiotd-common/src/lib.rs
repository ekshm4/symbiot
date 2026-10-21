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
/// `syscalls/sys_enter_exit_group`'s `error_code` — the status a process passed
/// to `exit_group`, which IS its exit code.
pub const CFG_EXITGROUP_CODE_OFF: u32 = 4;
/// `signal/signal_generate`'s `sig` and `pid`.
pub const CFG_SIGNAL_SIG_OFF: u32 = 5;
pub const CFG_SIGNAL_PID_OFF: u32 = 6;

/// What we learned about how a process is about to end, recorded before
/// `sched_process_exit` fires.
///
/// Behaviour 3 wants the exit code and the killing signal. The exit tracepoint
/// exposes neither, and the task is gone before userspace could look. Rather
/// than reach into `task_struct->exit_code` — which needs CO-RE and a per-kernel
/// offset — this is collected from two tracepoints that DO publish it in their
/// format files, the same way every other offset here is resolved:
///
///   * a normal exit calls `exit_group`, whose `error_code` is the status;
///   * a process killed by a signal never gets there, so the signal is taken
///     from `signal_generate` instead.
///
/// `exit_group_seen` is what makes the two unambiguous: if it is set the process
/// ended on its own terms and any signal it had received earlier (a SIGCHLD,
/// say) is irrelevant.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingExit {
    pub code: i32,
    pub signal: u32,
    pub exit_group_seen: u32,
    pub _pad: u32,
}
pub const N_CFG: u32 = 7;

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

// The user-side helpers (`cstr`, `argv`, and aya's `Pod` impls) live in
// `agent/ebpf-probe`, not here. This crate is compiled into the BPF object, so
// it must stay `no_std` and must not depend on aya — putting std-and-aya code
// behind a feature flag in a no_std crate means every build has to remember
// which half it is compiling.

pub mod network;
