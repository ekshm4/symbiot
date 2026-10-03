//! Types shared by the S3 attribution probes and the loader. Throwaway spike code.
#![no_std]

pub const EXE_LEN: usize = 128;

/// Tracepoint field offsets, read from /sys/kernel/tracing/.../format by
/// userspace and passed in, because they differ between kernels: on 7.0
/// `sched_process_fork` uses __data_loc for the comm fields (parent_pid @12,
/// child_pid @20), while on 5.15 the comms are inline char[16] (parent_pid @24,
/// child_pid @44).
pub const CFG_EXEC_FILENAME_OFF: u32 = 0;
pub const CFG_FORK_PARENT_PID_OFF: u32 = 1;
pub const CFG_FORK_CHILD_PID_OFF: u32 = 2;
pub const CFG_CGROUP_MKDIR_ID_OFF: u32 = 3;
pub const CFG_CGROUP_MKDIR_PATH_OFF: u32 = 4;
pub const N_CFG: u32 = 5;

/// cgroup path length kept per cgroup id.
pub const CGPATH_LEN: usize = 128;

/// Counter slots (per-CPU, summed in userspace).
pub const ST_EXEC: u32 = 0;
pub const ST_FORK_INHERITED: u32 = 1;
pub const ST_CONNECT: u32 = 2;
pub const ST_CONNECT_NO_EXE: u32 = 3;
pub const ST_EXEC_READ_FAIL: u32 = 4;
pub const ST_CGROUP_MKDIR: u32 = 5;
pub const N_STATS: u32 = 6;

/// What we know about a process, captured at exec and inherited across fork.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExecInfo {
    pub exe: [u8; EXE_LEN],
    pub cgroup_id: u64,
    /// 1 if this entry came from a fork rather than this pid's own exec.
    pub inherited: u32,
    pub _pad: u32,
}

/// One outbound connection, with everything needed to attribute it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConnEvent {
    pub tgid: u32,
    pub pid: u32,
    pub uid: u32,
    /// 1 if an exe was found for this pid, 0 if not.
    pub have_exe: u32,
    pub ts_ns: u64,
    /// cgroup id at connect time; userspace maps it to a container.
    pub cgroup_id: u64,
    pub daddr: u32,
    pub dport: u16,
    pub inherited: u16,
    pub comm: [u8; 16],
    pub exe: [u8; EXE_LEN],
}

#[cfg(feature = "user")]
unsafe impl aya::Pod for ExecInfo {}
#[cfg(feature = "user")]
unsafe impl aya::Pod for ConnEvent {}
