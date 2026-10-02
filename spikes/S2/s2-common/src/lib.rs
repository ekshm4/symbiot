//! Records, counters and config shared by the S2 eBPF programs and the loader.
//! Throwaway spike code (see ../../README.md).
#![no_std]

pub const KIND_EXEC: u32 = 1;
pub const KIND_EXIT: u32 = 2;
pub const KIND_TCP_CONNECT: u32 = 3;
pub const KIND_UDP_SEND: u32 = 4;
pub const KIND_DNS: u32 = 5;

/// Rate-limit sources, matching performance-budget behavior 2/3.
pub const SRC_PROCESS: u32 = 0;
pub const SRC_NETWORK: u32 = 1;
pub const SRC_DNS: u32 = 2;
pub const N_SRC: u32 = 3;
/// CFG slot (past the per-source ones): 1 = submit with BPF_RB_NO_WAKEUP.
pub const CFG_NO_WAKEUP: u32 = 3;
pub const N_CFG: u32 = 4;

/// STATS slots (per-CPU, summed in userspace).
pub const ST_SUBMITTED: u32 = 0;
pub const ST_DROP_RINGFULL: u32 = 1;
pub const ST_DROP_RATELIMIT: u32 = 2;
pub const N_STATS: u32 = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub kind: u32,
    pub pid: u32,
    pub tgid: u32,
    pub uid: u32,
    /// bpf_ktime_get_ns() at capture, comparable with CLOCK_MONOTONIC in userspace.
    pub ts_ns: u64,
    pub daddr: u32,
    pub dport: u16,
    pub _pad: u16,
    pub comm: [u8; 16],
}

/// Per-CPU token bucket, one per source (performance-budget behavior 1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bucket {
    pub tokens: u64,
    pub last_ns: u64,
}

/// Per-source events/sec allowance. 0 disables limiting for that source.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cfg {
    pub eps: [u64; N_SRC as usize],
}

#[cfg(feature = "user")]
unsafe impl aya::Pod for Record {}
#[cfg(feature = "user")]
unsafe impl aya::Pod for Bucket {}
#[cfg(feature = "user")]
unsafe impl aya::Pod for Cfg {}
