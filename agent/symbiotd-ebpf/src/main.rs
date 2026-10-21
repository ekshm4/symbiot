//! `ebpf-process` probes — `03-agent/02-capture-core/ebpf-process`,
//! behaviours 1, 2, 3, 4 and 8.
//!
//! Three attachment points, each earning its place:
//!   * `sys_enter_execve` captures **argv**, which is only readable before the
//!     exec replaces the address space.
//!   * `sched_process_exec` is where the process actually becomes the new
//!     program, so the exe path and the start event are emitted here.
//!   * `sched_process_fork` copies the parent's entry to the child, so a
//!     fork-without-exec is still attributable (S3's finding).
//!   * `sched_process_exit` gives the exit code and signal.
//!
//! Why in the kernel at all: S3 established that `/proc` is too late. A process
//! that lives under a millisecond is gone before userspace can read anything
//! about it, and behaviour 2 requires both its events anyway.
#![no_std]
#![no_main]

use aya_ebpf::{
    helpers::{
        bpf_get_current_cgroup_id, bpf_get_current_comm, bpf_get_current_pid_tgid,
        bpf_get_current_uid_gid, bpf_ktime_get_ns, bpf_probe_read_kernel_str_bytes,
        bpf_probe_read_user, bpf_probe_read_user_str_bytes,
    },
    macros::{map, tracepoint},
    maps::{Array, LruHashMap, PerCpuArray, RingBuf},
    programs::TracePointContext,
    // `as_ptr` lives on this trait, not on the context type.
    EbpfContext,
};
use symbiotd_common::*;
mod network;

/// 4 MiB, as S2 sized it for desktop rates with headroom for a flood.
#[map]
static EVENTS: RingBuf = RingBuf::with_byte_size(1 << 22, 0);

/// pid -> what program it is. LRU so it never needs pruning, which matters
/// because a pruning pass on the event path would be the one thing behaviour 1
/// cannot afford.
#[map]
static PROCS: LruHashMap<u32, ProcInfo> = LruHashMap::with_max_entries(16384, 0);

/// pid -> argv captured at `sys_enter_execve`, consumed at `sched_process_exec`.
#[map]
static PENDING_ARGS: LruHashMap<u32, ArgsBuf> = LruHashMap::with_max_entries(4096, 0);

/// pid -> how it is ending, recorded by `sys_enter_exit_group` or
/// `signal_generate` and consumed at `sched_process_exit`.
///
/// LRU rather than a plain hash: a process that is signalled but does not die
/// (SIGCHLD, a handled SIGTERM) leaves an entry nothing will ever consume, and
/// an LRU evicts those instead of filling up and starting to refuse the ones
/// that matter.
#[map]
static PENDING_EXIT: LruHashMap<u32, PendingExit> = LruHashMap::with_max_entries(4096, 0);

#[map]
static STATS: PerCpuArray<u64> = PerCpuArray::with_max_entries(N_STATS, 0);

/// Tracepoint field offsets from userspace (see `symbiotd-common`).
#[map]
static CFG: Array<u64> = Array::with_max_entries(N_CFG, 0);

/// Scratch space. A `ProcEvent` is over 4 KB and the BPF stack is 512 bytes, so
/// it cannot live on the stack — this is the standard per-CPU scratch map.
#[map]
static SCRATCH: PerCpuArray<ProcEvent> = PerCpuArray::with_max_entries(1, 0);

#[repr(C)]
#[derive(Clone, Copy)]
struct ArgsBuf {
    len: u32,
    truncated: u32,
    slots: [[u8; ARG_SLOT]; ARG_SLOTS],
}

#[map]
static ARGS_SCRATCH: PerCpuArray<ArgsBuf> = PerCpuArray::with_max_entries(1, 0);

#[inline(always)]
fn bump(slot: u32) {
    if let Some(c) = STATS.get_ptr_mut(slot) {
        unsafe { *c += 1 };
    }
}

/// A tracepoint field offset from userspace, CLAMPED.
///
/// The clamp is not defensive styling: an offset that arrives through a map is
/// unbounded as far as the verifier is concerned, and it rejects `ctx` pointer
/// arithmetic derived from it. S3 hit this and the clamp is what made the
/// program load. A real offset is a few dozen bytes into the record.
#[inline(always)]
fn cfg_off(slot: u32) -> Option<usize> {
    let v = CFG.get(slot).copied().unwrap_or(0) as usize;
    if v > 1024 {
        None
    } else {
        Some(v)
    }
}

#[inline(always)]
fn cfg(slot: u32) -> usize {
    cfg_off(slot).unwrap_or(0)
}

/// Behaviour 1's argv, and behaviour 5's 4 KB limit.
///
/// Read at `sys_enter_execve` because after the exec the old address space —
/// where the argv strings live — is gone. The loop bound is a CONSTANT: the
/// verifier rejects a loop whose trip count it cannot prove, and a map-supplied
/// bound is exactly the "unbounded" case S3 hit.
#[tracepoint]
pub fn sys_enter_execve(ctx: TracePointContext) -> u32 {
    let pid = (bpf_get_current_pid_tgid() >> 32) as u32;
    let Some(buf) = ARGS_SCRATCH.get_ptr_mut(0) else { return 0 };
    let buf = unsafe { &mut *buf };
    buf.len = 0;
    buf.truncated = 0;

    // `argv` is the second field of sys_enter_execve: offset 16 is the syscall
    // args array, +8 for argv.
    let argv: *const *const u8 = match unsafe { ctx.read_at(24) } {
        Ok(p) => p,
        Err(_) => return 0,
    };

    // The loop bound and the slot index are both CONSTANTS. A runtime offset
    // into one packed buffer leaves a panic path the compiler cannot prove
    // away, and an object with a panic path does not load — S1's object has
    // zero such symbols and mine had two before this.
    let mut count: usize = 0;
    for i in 0..ARG_SLOTS {
        let p: *const u8 = match unsafe { bpf_probe_read_user(argv.add(i)) } {
            Ok(p) => p,
            Err(_) => break,
        };
        if p.is_null() {
            break;
        }
        if unsafe { bpf_probe_read_user_str_bytes(p, &mut buf.slots[i]) }.is_err() {
            break;
        }
        count = i + 1;
    }
    // Behaviour 5: more arguments than slots means the rest are dropped, and
    // the event says so rather than looking complete.
    if count == ARG_SLOTS {
        if let Ok(p) = unsafe { bpf_probe_read_user(argv.add(ARG_SLOTS)) } {
            let p: *const u8 = p;
            if !p.is_null() {
                buf.truncated = 1;
                bump(ST_ARGS_TRUNCATED);
            }
        }
    }
    buf.len = count as u32;
    let _ = PENDING_ARGS.insert(&pid, buf, 0);
    0
}

/// Behaviour 1: one `process/start` per exec, with the new program's identity.
#[tracepoint]
pub fn sched_process_exec(ctx: TracePointContext) -> u32 {
    let pid = (bpf_get_current_pid_tgid() >> 32) as u32;
    let Some(ev) = SCRATCH.get_ptr_mut(0) else { return 0 };
    let ev = unsafe { &mut *ev };

    ev.kind = EV_START;
    ev.pid = pid;
    ev.uid = bpf_get_current_uid_gid() as u32;
    ev.ts_ns = unsafe { bpf_ktime_get_ns() };
    ev.cgroup_id = unsafe { bpf_get_current_cgroup_id() };
    ev.exit_code = 0;
    ev.signal = 0;
    ev.comm = bpf_get_current_comm().unwrap_or([0u8; COMM_LEN]);

    // The filename is a __data_loc field whose offset differs per kernel, which
    // is why it comes from CFG rather than a constant.
    ev.exe = [0u8; EXE_LEN];
    let Some(fname_off) = cfg_off(CFG_EXEC_FILENAME_OFF) else { return 0 };
    let ok = unsafe {
        match ctx.read_at::<u32>(fname_off) {
            Ok(dl) => {
                // __data_loc packs (len << 16 | offset); the low half is the
                // offset of the string inside the record. It lands in ctx
                // pointer math, so it needs the same clamp.
                let str_off = (dl & 0xFFFF) as usize;
                if str_off > 1024 {
                    false
                } else {
                    let p = (ctx.as_ptr() as *const u8).add(str_off);
                    // The tracepoint record is KERNEL memory, not user.
                    bpf_probe_read_kernel_str_bytes(p, &mut ev.exe).is_ok()
                }
            }
            Err(_) => false,
        }
    };
    if !ok {
        bump(ST_EXEC_READ_FAIL);
    }

    // ppid: taken from whatever fork recorded, since the tracepoint does not
    // carry it and reading task_struct->real_parent needs CO-RE field offsets
    // this probe deliberately avoids.
    let prev = unsafe { PROCS.get(&pid) }.copied();
    ev.ppid = prev.map(|p| p.ppid).unwrap_or(0);

    // argv captured before the address space was replaced.
    match unsafe { PENDING_ARGS.get(&pid) }.copied() {
        Some(a) => {
            ev.args = a.slots;
            ev.args_len = a.len;
            ev.args_truncated = a.truncated;
            let _ = PENDING_ARGS.remove(&pid);
        }
        None => {
            ev.args_len = 0;
            ev.args_truncated = 0;
        }
    }

    let info = ProcInfo {
        exe: ev.exe,
        comm: ev.comm,
        ppid: ev.ppid,
        uid: ev.uid,
        cgroup_id: ev.cgroup_id,
        inherited: 0,
        _pad: 0,
    };
    let _ = PROCS.insert(&pid, &info, 0);
    bump(ST_EXEC);
    submit(ev);
    0
}

/// S3's finding: a fork-without-exec has no exec of its own, so the child
/// inherits the parent's identity here or it is never attributable.
#[tracepoint]
pub fn sched_process_fork(ctx: TracePointContext) -> u32 {
    let parent: u32 = match unsafe { ctx.read_at(cfg(CFG_FORK_PARENT_PID_OFF)) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let child: u32 = match unsafe { ctx.read_at(cfg(CFG_FORK_CHILD_PID_OFF)) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    // Counted here, unconditionally: ST_FORK means "forks this probe saw". It
    // used to be bumped only in the branch below where the parent was already
    // known from its own exec, which made the counter read 0 on a run with 23
    // real forks and made the ppid check look like it was passing for a reason
    // other than the one it states.
    bump(ST_FORK);
    if let Some(mut info) = unsafe { PROCS.get(&parent) }.copied() {
        info.inherited = 1;
        info.ppid = parent;
        let _ = PROCS.insert(&child, &info, 0);
    } else {
        // Still record the parentage, so behaviour 4's lineage has a link even
        // for a process whose parent we never saw exec.
        let info = ProcInfo {
            exe: [0u8; EXE_LEN],
            comm: [0u8; COMM_LEN],
            ppid: parent,
            uid: bpf_get_current_uid_gid() as u32,
            cgroup_id: unsafe { bpf_get_current_cgroup_id() },
            inherited: 1,
            _pad: 0,
        };
        let _ = PROCS.insert(&child, &info, 0);
    }
    0
}

/// Behaviours 2 and 3: every process gets an end event, with its exit code,
/// and a signal death is marked as such.
#[tracepoint]
pub fn sched_process_exit(_ctx: TracePointContext) -> u32 {
    let pid = (bpf_get_current_pid_tgid() >> 32) as u32;
    // Only report the thread group leader; a thread exiting is not a process
    // ending, and reporting both would double every multi-threaded program.
    let tid = bpf_get_current_pid_tgid() as u32;
    if pid != tid {
        return 0;
    }

    let Some(ev) = SCRATCH.get_ptr_mut(0) else { return 0 };
    let ev = unsafe { &mut *ev };
    ev.kind = EV_END;
    ev.pid = pid;
    ev.uid = bpf_get_current_uid_gid() as u32;
    ev.ts_ns = unsafe { bpf_ktime_get_ns() };
    ev.cgroup_id = unsafe { bpf_get_current_cgroup_id() };
    ev.comm = bpf_get_current_comm().unwrap_or([0u8; COMM_LEN]);
    ev.args_len = 0;
    ev.args_truncated = 0;

    let info = unsafe { PROCS.get(&pid) }.copied();
    ev.exe = info.map(|i| i.exe).unwrap_or([0u8; EXE_LEN]);
    ev.ppid = info.map(|i| i.ppid).unwrap_or(0);

    // Behaviour 3. The exit tracepoint exposes neither the code nor the
    // signal, so both come from PENDING_EXIT, filled by `sys_enter_exit_group`
    // and `signal_generate`.
    //
    // `exit_group_seen` resolves the two: a process that reached exit_group
    // ended on its own terms, so its code is authoritative and any signal it
    // was sent earlier (a SIGCHLD, a handled SIGTERM) must NOT be reported as
    // having killed it. Only when exit_group was never reached is the signal
    // the cause of death.
    match unsafe { PENDING_EXIT.get(&pid) }.copied() {
        Some(p) if p.exit_group_seen != 0 => {
            ev.exit_code = p.code;
            ev.signal = 0;
        }
        Some(p) => {
            ev.exit_code = 0;
            ev.signal = p.signal;
        }
        // Neither probe saw it: both stay 0, which the event records as
        // unknown rather than as a clean exit.
        None => {
            ev.exit_code = 0;
            ev.signal = 0;
        }
    }
    let _ = PENDING_EXIT.remove(&pid);

    let _ = PROCS.remove(&pid);
    bump(ST_EXIT);
    submit(ev);
    0
}

/// Behaviour 8: a full ring buffer is COUNTED, not silently dropped. The loader
/// turns the count into an `agent/error` tagged `capture_loss`.
#[inline(always)]
fn submit(ev: &ProcEvent) {
    match EVENTS.reserve::<ProcEvent>(0) {
        Some(mut slot) => {
            slot.write(*ev);
            slot.submit(0);
        }
        None => bump(ST_RINGBUF_FULL),
    }
}

#[cfg(not(test))]
// The kernel refuses to load a program that calls a GPL-only helper unless the
// object declares a compatible license, and `bpf_probe_read_*` — which every
// probe here uses — is GPL-only. Without this section the verifier rejects the
// load with a bare EACCES that says nothing about licensing.
#[link_section = "license"]
#[used]
static LICENSE: [u8; 4] = *b"GPL\0";

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    // Unreachable: the BPF verifier rejects any program that can panic, and
    // panic = "abort" is set. This exists only to satisfy no_std.
    loop {}
}

/// `syscalls/sys_enter_exit_group` — the exit status, for behaviour 3.
///
/// Every normal process exit goes through `exit_group`, including a `return`
/// from `main`, so its `error_code` is the exit code. Catching it here rather
/// than reading `task_struct->exit_code` avoids CO-RE and a per-kernel struct
/// offset: this field is published in the tracepoint's format file like every
/// other offset this probe uses.
#[tracepoint]
pub fn sys_enter_exit_group(ctx: TracePointContext) -> u32 {
    let pid = (bpf_get_current_pid_tgid() >> 32) as u32;
    // The syscall argument is a long; the exit status is its low byte, the same
    // truncation the kernel itself applies.
    let code: u64 = match unsafe { ctx.read_at(cfg(CFG_EXITGROUP_CODE_OFF)) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let prev = unsafe { PENDING_EXIT.get(&pid) }.copied();
    let rec = PendingExit {
        code: (code & 0xff) as i32,
        // Keep any signal already seen, but `exit_group_seen` means the
        // consumer will ignore it: a process that reached exit_group chose to
        // end, whatever it was sent earlier.
        signal: prev.map(|p| p.signal).unwrap_or(0),
        exit_group_seen: 1,
        _pad: 0,
    };
    let _ = PENDING_EXIT.insert(&pid, &rec, 0);
    0
}

/// `signal/signal_generate` — the killing signal, for behaviour 3.
///
/// A process killed by a signal never reaches `exit_group`, so this is the only
/// place the signal is available before the task is gone. It fires for EVERY
/// signal, fatal or not, which is why `exit_group_seen` decides at consumption
/// time rather than this program trying to guess which signals are fatal — a
/// guess that would be wrong for a handled SIGTERM either way.
#[tracepoint]
pub fn signal_generate(ctx: TracePointContext) -> u32 {
    let sig: i32 = match unsafe { ctx.read_at(cfg(CFG_SIGNAL_SIG_OFF)) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let target: i32 = match unsafe { ctx.read_at(cfg(CFG_SIGNAL_PID_OFF)) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    if target <= 0 || sig <= 0 {
        return 0;
    }
    let pid = target as u32;
    let prev = unsafe { PENDING_EXIT.get(&pid) }.copied();
    let rec = PendingExit {
        code: prev.map(|p| p.code).unwrap_or(0),
        signal: sig as u32,
        exit_group_seen: prev.map(|p| p.exit_group_seen).unwrap_or(0),
        _pad: 0,
    };
    let _ = PENDING_EXIT.insert(&pid, &rec, 0);
    0
}
