//! S3 spike: attribute every outbound connection to a program.
//!
//! The hard cases are short-lived processes (gone before userspace can read
//! /proc) and fork-without-exec (the child has no exec of its own). Both are
//! handled in the kernel, at connect time, while the process is still alive:
//!   * `sched_process_exec` caches the exe path per pid,
//!   * `sched_process_fork` copies the parent's entry to the child,
//!   * `tcp_connect` joins against that cache and ships the answer with the event.
//! Throwaway code.
#![no_std]
#![no_main]

use aya_ebpf::{
    helpers::{
        bpf_get_current_cgroup_id, bpf_get_current_comm, bpf_get_current_pid_tgid,
        bpf_get_current_uid_gid, bpf_ktime_get_ns, bpf_probe_read_kernel,
        bpf_probe_read_kernel_str_bytes,
    },
    macros::{kprobe, map, tracepoint},
    maps::{Array, LruHashMap, PerCpuArray, RingBuf},
    programs::{ProbeContext, TracePointContext},
    EbpfContext,
};
use s3_common::*;

#[map]
static EVENTS: RingBuf = RingBuf::with_byte_size(1 << 22, 0);

/// pid -> what program it is. LRU so it never needs pruning.
#[map]
static EXECS: LruHashMap<u32, ExecInfo> = LruHashMap::with_max_entries(16384, 0);

#[map]
static STATS: PerCpuArray<u64> = PerCpuArray::with_max_entries(N_STATS, 0);

/// cgroup id -> cgroup path, recorded when the cgroup is created. A
/// `docker run --rm` cgroup directory is gone before userspace can stat it, so
/// resolving the id afterwards has to come from here, not the filesystem.
#[map]
static CGROUPS: LruHashMap<u64, [u8; CGPATH_LEN]> = LruHashMap::with_max_entries(4096, 0);

/// Tracepoint field offsets, supplied by userspace (see s3-common).
#[map]
static CFG: Array<u64> = Array::with_max_entries(N_CFG, 0);

#[inline(always)]
fn bump(slot: u32) {
    if let Some(p) = STATS.get_ptr_mut(slot) {
        unsafe { *p += 1 };
    }
}

/// A value read from a map is unbounded as far as the verifier is concerned, and
/// "math between ctx pointer and register with unbounded min value is not
/// allowed". Clamping it here is what makes the pointer arithmetic verifiable.
const MAX_FIELD_OFF: usize = 64;

#[inline(always)]
fn cfg_off(slot: u32) -> Option<usize> {
    let v = CFG.get(slot).copied().unwrap_or(0) as usize;
    if v == 0 || v > MAX_FIELD_OFF {
        None
    } else {
        Some(v)
    }
}

#[tracepoint]
pub fn sched_process_exec(ctx: TracePointContext) -> u32 {
    let tgid = (bpf_get_current_pid_tgid() >> 32) as u32;
    let mut info = ExecInfo {
        exe: [0u8; EXE_LEN],
        cgroup_id: unsafe { bpf_get_current_cgroup_id() },
        inherited: 0,
        _pad: 0,
    };
    // __data_loc: low 16 bits are the offset of the string inside the record.
    let Some(off) = cfg_off(CFG_EXEC_FILENAME_OFF) else { return 0 };
    let ok = unsafe {
        match ctx.read_at::<u32>(off) {
            Ok(dl) => {
                // Same clamp again: the string offset also lands in ctx pointer math.
                let str_off = (dl & 0xFFFF) as usize;
                if str_off > 1024 {
                    false
                } else {
                    let p = (ctx.as_ptr() as *const u8).add(str_off);
                    bpf_probe_read_kernel_str_bytes(p, &mut info.exe).is_ok()
                }
            }
            Err(_) => false,
        }
    };
    if !ok {
        bump(ST_EXEC_READ_FAIL);
    }
    let _ = EXECS.insert(&tgid, &info, 0);
    bump(ST_EXEC);
    0
}

/// A forked child runs the same program until it execs, so copy the parent's
/// entry. Without this, every fork-without-exec connection is unattributed.
#[tracepoint]
pub fn sched_process_fork(ctx: TracePointContext) -> u32 {
    let (Some(poff), Some(coff)) =
        (cfg_off(CFG_FORK_PARENT_PID_OFF), cfg_off(CFG_FORK_CHILD_PID_OFF))
    else {
        return 0;
    };
    let ppid: u32 = match unsafe { ctx.read_at::<i32>(poff) } {
        Ok(v) => v as u32,
        Err(_) => return 0,
    };
    let cpid: u32 = match unsafe { ctx.read_at::<i32>(coff) } {
        Ok(v) => v as u32,
        Err(_) => return 0,
    };
    if let Some(parent) = unsafe { EXECS.get(&ppid) } {
        let mut child = *parent;
        child.inherited = 1;
        let _ = EXECS.insert(&cpid, &child, 0);
        bump(ST_FORK_INHERITED);
    }
    0
}

#[inline(always)]
unsafe fn sock_dest(sk: *const u8) -> (u32, u16) {
    let daddr: u32 = bpf_probe_read_kernel(sk as *const u32).unwrap_or(0);
    let dport_be: u16 = bpf_probe_read_kernel(sk.add(12) as *const u16).unwrap_or(0);
    (daddr, u16::from_be(dport_be))
}

/// int tcp_connect(struct sock *sk)
#[kprobe]
pub fn tcp_connect(ctx: ProbeContext) -> u32 {
    let sk: *const u8 = match ctx.arg(0) {
        Some(p) => p,
        None => return 0,
    };
    let (daddr, dport) = unsafe { sock_dest(sk) };
    let pid_tgid = bpf_get_current_pid_tgid();
    let tgid = (pid_tgid >> 32) as u32;

    let Some(mut slot) = EVENTS.reserve::<ConnEvent>(0) else { return 0 };
    let mut ev = ConnEvent {
        tgid,
        pid: pid_tgid as u32,
        uid: bpf_get_current_uid_gid() as u32,
        have_exe: 0,
        ts_ns: unsafe { bpf_ktime_get_ns() },
        cgroup_id: unsafe { bpf_get_current_cgroup_id() },
        daddr,
        dport,
        inherited: 0,
        comm: bpf_get_current_comm().unwrap_or([0u8; 16]),
        exe: [0u8; EXE_LEN],
    };
    // Join against the exec cache while the process is still alive. This is the
    // whole trick for short-lived processes.
    if let Some(info) = unsafe { EXECS.get(&tgid) } {
        let mut i = 0;
        while i < EXE_LEN {
            ev.exe[i] = info.exe[i];
            i += 1;
        }
        ev.have_exe = 1;
        ev.inherited = info.inherited as u16;
    } else {
        bump(ST_CONNECT_NO_EXE);
    }
    bump(ST_CONNECT);
    slot.write(ev);
    slot.submit(0);
    0
}

#[tracepoint]
pub fn cgroup_mkdir(ctx: TracePointContext) -> u32 {
    let (Some(id_off), Some(path_off)) =
        (cfg_off(CFG_CGROUP_MKDIR_ID_OFF), cfg_off(CFG_CGROUP_MKDIR_PATH_OFF))
    else {
        return 0;
    };
    let id: u64 = match unsafe { ctx.read_at::<u64>(id_off) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let dl: u32 = match unsafe { ctx.read_at::<u32>(path_off) } {
        Ok(v) => v,
        Err(_) => return 0,
    };
    let str_off = (dl & 0xFFFF) as usize;
    if str_off > 1024 {
        return 0;
    }
    let mut path = [0u8; CGPATH_LEN];
    let ok = unsafe {
        let p = (ctx.as_ptr() as *const u8).add(str_off);
        bpf_probe_read_kernel_str_bytes(p, &mut path).is_ok()
    };
    if ok {
        let _ = CGROUPS.insert(&id, &path, 0);
        bump(ST_CGROUP_MKDIR);
    }
    0
}

#[tracepoint]
pub fn sched_process_exit(_ctx: TracePointContext) -> u32 {
    let pid_tgid = bpf_get_current_pid_tgid();
    let tgid = (pid_tgid >> 32) as u32;
    // Only the thread-group leader's exit means the process is gone.
    if pid_tgid as u32 == tgid {
        let _ = EXECS.remove(&tgid);
    }
    0
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[link_section = "license"]
#[no_mangle]
static LICENSE: [u8; 4] = *b"GPL\0";
