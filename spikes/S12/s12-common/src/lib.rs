//! Record shared by the S1 eBPF programs and the userspace loader.
//! Throwaway spike code (see ../../README.md).
#![no_std]

pub const KIND_EXEC: u32 = 1;
pub const KIND_EXIT: u32 = 2;
pub const KIND_TCP_CONNECT: u32 = 3;
pub const KIND_UDP_SEND: u32 = 4;
pub const KIND_DNS: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Record {
    pub kind: u32,
    pub pid: u32,
    pub tgid: u32,
    pub uid: u32,
    pub ts_ns: u64,
    /// IPv4 destination in network byte order (0 if not IPv4 / unknown).
    pub daddr: u32,
    /// Destination port in host byte order.
    pub dport: u16,
    pub _pad: u16,
    pub comm: [u8; 16],
}

#[cfg(feature = "user")]
unsafe impl aya::Pod for Record {}
