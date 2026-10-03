//! S2 spike: the S1 probes plus per-CPU token-bucket rate limiting and drop
//! counters, so the capture layer's cost and shedding can be measured.
//! Throwaway code. Offsets as in S1 (skc_daddr @0, skc_dport @12, msg_name @0).
#![no_std]
#![no_main]

use aya_ebpf::{
    helpers::{
        bpf_get_current_comm, bpf_get_current_pid_tgid, bpf_get_current_uid_gid,
        bpf_ktime_get_ns, bpf_probe_read_kernel,
    },
    macros::{kprobe, map, tracepoint},
    maps::{Array, PerCpuArray, RingBuf},
    programs::{ProbeContext, TracePointContext},
};
use s2_common::*;

#[map]
static EVENTS: RingBuf = RingBuf::with_byte_size(1 << 22, 0);

#[map]
static STATS: PerCpuArray<u64> = PerCpuArray::with_max_entries(N_STATS, 0);

#[map]
static BUCKETS: PerCpuArray<Bucket> = PerCpuArray::with_max_entries(N_SRC, 0);

/// Per-source events/sec, written by userspace. 0 = unlimited.
#[map]
static CFG: Array<u64> = Array::with_max_entries(N_CFG, 0);

#[inline(always)]
fn bump(slot: u32) {
    if let Some(p) = STATS.get_ptr_mut(slot) {
        unsafe { *p += 1 };
    }
}

/// Per-CPU token bucket. Returns true if this event is within budget.
/// Burst is capped at one second's worth of tokens.
#[inline(always)]
fn allowed(src: u32, now: u64) -> bool {
    let eps = match CFG.get(src) {
        Some(v) => *v,
        None => return true,
    };
    if eps == 0 {
        return true; // limiting disabled for this source
    }
    let b = match BUCKETS.get_ptr_mut(src) {
        Some(b) => b,
        None => return true,
    };
    unsafe {
        if (*b).last_ns == 0 {
            (*b).last_ns = now;
            (*b).tokens = eps;
        }
        let elapsed = now.wrapping_sub((*b).last_ns);
        if elapsed > 0 {
            // tokens to add = elapsed_ns * eps / 1e9
            let add = elapsed.wrapping_mul(eps) / 1_000_000_000;
            if add > 0 {
                (*b).tokens = core::cmp::min(eps, (*b).tokens.wrapping_add(add));
                (*b).last_ns = now;
            }
        }
        if (*b).tokens > 0 {
            (*b).tokens -= 1;
            true
        } else {
            false
        }
    }
}

#[inline(always)]
fn submit(kind: u32, src: u32, daddr: u32, dport: u16) {
    let now = unsafe { bpf_ktime_get_ns() };
    if !allowed(src, now) {
        bump(ST_DROP_RATELIMIT);
        return;
    }
    // flags 0 = adaptive wakeup; 1 = BPF_RB_NO_WAKEUP (userspace drains on its
    // own timer instead of being woken per event).
    let sflags: u64 = match CFG.get(CFG_NO_WAKEUP) {
        Some(1) => 1,
        _ => 0,
    };
    match EVENTS.reserve::<Record>(0) {
        Some(mut slot) => {
            let pid_tgid = bpf_get_current_pid_tgid();
            let rec = Record {
                kind,
                pid: pid_tgid as u32,
                tgid: (pid_tgid >> 32) as u32,
                uid: bpf_get_current_uid_gid() as u32,
                ts_ns: now,
                daddr,
                dport,
                _pad: 0,
                comm: bpf_get_current_comm().unwrap_or([0u8; 16]),
            };
            slot.write(rec);
            slot.submit(sflags);
            bump(ST_SUBMITTED);
        }
        None => bump(ST_DROP_RINGFULL),
    }
}

#[tracepoint]
pub fn sched_process_exec(_ctx: TracePointContext) -> u32 {
    submit(KIND_EXEC, SRC_PROCESS, 0, 0);
    0
}

#[tracepoint]
pub fn sched_process_exit(_ctx: TracePointContext) -> u32 {
    let pid_tgid = bpf_get_current_pid_tgid();
    if pid_tgid as u32 == (pid_tgid >> 32) as u32 {
        submit(KIND_EXIT, SRC_PROCESS, 0, 0);
    }
    0
}

#[inline(always)]
unsafe fn sock_dest(sk: *const u8) -> (u32, u16) {
    let daddr: u32 = bpf_probe_read_kernel(sk as *const u32).unwrap_or(0);
    let dport_be: u16 = bpf_probe_read_kernel(sk.add(12) as *const u16).unwrap_or(0);
    (daddr, u16::from_be(dport_be))
}

#[kprobe]
pub fn tcp_connect(ctx: ProbeContext) -> u32 {
    let sk: *const u8 = match ctx.arg(0) {
        Some(p) => p,
        None => return 0,
    };
    let (daddr, dport) = unsafe { sock_dest(sk) };
    submit(KIND_TCP_CONNECT, SRC_NETWORK, daddr, dport);
    0
}

#[kprobe]
pub fn udp_sendmsg(ctx: ProbeContext) -> u32 {
    let sk: *const u8 = match ctx.arg(0) {
        Some(p) => p,
        None => return 0,
    };
    let msg: *const u8 = match ctx.arg(1) {
        Some(p) => p,
        None => return 0,
    };
    let (mut daddr, mut dport) = unsafe { sock_dest(sk) };
    if dport == 0 {
        unsafe {
            let name: *const u8 =
                bpf_probe_read_kernel(msg as *const *const u8).unwrap_or(core::ptr::null());
            if !name.is_null() {
                let family: u16 = bpf_probe_read_kernel(name as *const u16).unwrap_or(0);
                if family == 2 {
                    let p: u16 = bpf_probe_read_kernel(name.add(2) as *const u16).unwrap_or(0);
                    dport = u16::from_be(p);
                    daddr = bpf_probe_read_kernel(name.add(4) as *const u32).unwrap_or(0);
                }
            }
        }
    }
    let (kind, src) = if dport == 53 {
        (KIND_DNS, SRC_DNS)
    } else {
        (KIND_UDP_SEND, SRC_NETWORK)
    };
    submit(kind, src, daddr, dport);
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
