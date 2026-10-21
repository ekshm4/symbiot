//! Fixed ABI for TCP capture; every byte is initialized before ring submission.
#[repr(C)]#[derive(Clone,Copy,Default)]
pub struct TcpEvent{
 pub kind:u32,pub pid:u32,pub uid:u32,pub _pad:u32,
 pub ts_ns:u64,pub start_ticks:u64,pub duration_ns:u64,pub bytes_out:u64,pub bytes_in:u64,
 pub family:u16,pub sport:u16,pub dport:u16,pub direction:u16,
 pub saddr:[u8;16],pub daddr:[u8;16],pub comm:[u8;16],
}
#[repr(C)]#[derive(Clone,Copy)]
pub struct TcpOwner{pub pid:u32,pub uid:u32,pub start_ticks:u64,pub since_ns:u64,pub comm:[u8;16],pub direction:u16,pub _pad:[u8;6]}
pub const TCP_CONNECT:u32=1;pub const TCP_END:u32=2;pub const TCP_LISTEN:u32=3;
pub const NC_FAMILY:u32=0;pub const NC_SADDR4:u32=1;pub const NC_DADDR4:u32=2;pub const NC_SPORT:u32=3;pub const NC_DPORT:u32=4;pub const NC_SADDR6:u32=5;pub const NC_DADDR6:u32=6;pub const NC_BYTES_SENT:u32=7;pub const NC_BYTES_RECEIVED:u32=8;pub const NC_GROUP_LEADER:u32=9;pub const NC_START_BOOT:u32=10;pub const NC_HZ:u32=11;
pub const NC_SOCKET_SK:u32=12;
pub const N_NET_CFG:u32=13;
pub const NS_LOST:u32=0;pub const NS_READ_FAILED:u32=1;pub const NS_EMITTED:u32=2;pub const N_NET_STATS:u32=3;
