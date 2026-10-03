//! S1 spike: the three probe types symbiotd needs (process, connect, DNS).
//! Throwaway code. Field reads use offsets of `struct sock_common` and
//! `struct msghdr` that have been stable since long before 5.15
//! (skc_daddr @0, skc_dport @12; msg_name @0). Product code would use
//! generated vmlinux bindings instead.
#![no_std]
#![no_main]

use aya_ebpf::{
    helpers::{
        bpf_get_current_comm, bpf_get_current_pid_tgid, bpf_get_current_uid_gid,
        bpf_ktime_get_ns, bpf_probe_read_kernel,
    },
    macros::{kprobe, map, tracepoint},
    maps::RingBuf,
    programs::{ProbeContext, TracePointContext},
};
use symbiotd_common::*;

#[map]
static EVENTS: RingBuf = RingBuf::with_byte_size(1 << 22, 0);

#[inline(always)]
fn submit(kind: u32, daddr: u32, dport: u16) {
    if let Some(mut slot) = EVENTS.reserve::<Record>(0) {
        let pid_tgid = bpf_get_current_pid_tgid();
        let rec = Record {
            kind,
            pid: pid_tgid as u32,
            tgid: (pid_tgid >> 32) as u32,
            uid: bpf_get_current_uid_gid() as u32,
            ts_ns: unsafe { bpf_ktime_get_ns() },
            daddr,
            dport,
            _pad: 0,
            comm: bpf_get_current_comm().unwrap_or([0u8; 16]),
        };
        slot.write(rec);
        slot.submit(0);
    }
}

#[tracepoint]
pub fn sched_process_exec(_ctx: TracePointContext) -> u32 {
    submit(KIND_EXEC, 0, 0);
    0
}

#[tracepoint]
pub fn sched_process_exit(_ctx: TracePointContext) -> u32 {
    // Only report the thread-group leader exiting (a process, not a thread).
    let pid_tgid = bpf_get_current_pid_tgid();
    if pid_tgid as u32 == (pid_tgid >> 32) as u32 {
        submit(KIND_EXIT, 0, 0);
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
    submit(KIND_TCP_CONNECT, daddr, dport);
    0
}

/// int udp_sendmsg(struct sock *sk, struct msghdr *msg, size_t len)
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
        // Unconnected socket: destination is in msg->msg_name (sockaddr_in).
        unsafe {
            let name: *const u8 = bpf_probe_read_kernel(msg as *const *const u8).unwrap_or(core::ptr::null());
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
    let kind = if dport == 53 { KIND_DNS } else { KIND_UDP_SEND };
    submit(kind, daddr, dport);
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
