//! Bounded Windows process and TCP snapshots. Polling cannot see processes
//! that start and exit between scans; the Agent reports that gap to the UI.

use serde::Serialize;
use std::collections::HashMap;
use std::mem::size_of;
use std::net::Ipv4Addr;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INSUFFICIENT_BUFFER, FILETIME, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, MIB_TCPROW_OWNER_PID, MIB_TCP_STATE_ESTAB, MIB_TCP_STATE_LISTEN,
    MIB_TCP_STATE_TIME_WAIT, TCP_TABLE_OWNER_PID_ALL,
};
use windows_sys::Win32::Networking::WinSock::AF_INET;
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
};

const MAX_TCP_BYTES: usize = 16 * 1024 * 1024;
const MAX_ROWS: usize = 100_000;

#[derive(Clone, Debug, Serialize)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub name: String,
    pub start_ms: Option<u64>,
}

fn process_start_ms(pid: u32) -> Option<u64> {
    // Restricted processes may deny this query; their identity stays unknown.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return None;
    }
    let (mut created, mut exited, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    let ok =
        unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) } != 0;
    unsafe {
        CloseHandle(handle);
    }
    if !ok {
        return None;
    }
    let ticks = (u64::from(created.dwHighDateTime) << 32) | u64::from(created.dwLowDateTime);
    (ticks / 10_000).checked_sub(11_644_473_600_000)
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct TcpConnection {
    pub pid: u32,
    pub local_address: String,
    pub local_port: u16,
    pub remote_address: String,
    pub remote_port: u16,
    pub state: String,
}

pub fn processes() -> Result<Vec<Process>, String> {
    // SAFETY: the snapshot handle is checked and closed on every path.
    let handle = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if handle == INVALID_HANDLE_VALUE {
        return Err(format!(
            "Process snapshot failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut row = PROCESSENTRY32W::default();
    row.dwSize = size_of::<PROCESSENTRY32W>() as u32;
    let mut out = Vec::new();
    // SAFETY: row has the documented size and handle is a process snapshot.
    let mut found = unsafe { Process32FirstW(handle, &mut row) } != 0;
    while found && out.len() < MAX_ROWS {
        let end = row
            .szExeFile
            .iter()
            .position(|ch| *ch == 0)
            .unwrap_or(row.szExeFile.len());
        out.push(Process {
            pid: row.th32ProcessID,
            ppid: row.th32ParentProcessID,
            name: String::from_utf16_lossy(&row.szExeFile[..end]),
            start_ms: process_start_ms(row.th32ProcessID),
        });
        found = unsafe { Process32NextW(handle, &mut row) } != 0;
    }
    unsafe { CloseHandle(handle) };
    if out.len() == MAX_ROWS {
        return Err("Process snapshot exceeded the safe row limit.".into());
    }
    Ok(out)
}

pub fn tcp_connections() -> Result<Vec<TcpConnection>, String> {
    let mut bytes = 0u32;
    // SAFETY: the first call only asks Windows for the required buffer size.
    let first = unsafe {
        GetExtendedTcpTable(
            std::ptr::null_mut(),
            &mut bytes,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if first != ERROR_INSUFFICIENT_BUFFER || bytes as usize > MAX_TCP_BYTES || bytes < 4 {
        return Err(format!("TCP table sizing failed (Windows code {first})."));
    }
    // u64 storage is aligned for both the entry count and MIB_TCPROW_OWNER_PID.
    let mut storage = vec![0u64; (bytes as usize + 7) / 8];
    let allocated = storage.len() * 8;
    // SAFETY: the allocated buffer is at least `bytes` long and remains live.
    let result = unsafe {
        GetExtendedTcpTable(
            storage.as_mut_ptr().cast(),
            &mut bytes,
            0,
            AF_INET as u32,
            TCP_TABLE_OWNER_PID_ALL,
            0,
        )
    };
    if result != 0 || bytes as usize > allocated {
        return Err(format!("TCP table read failed (Windows code {result})."));
    }
    // SAFETY: the API wrote at least a DWORD and this buffer is aligned.
    let count = unsafe { *(storage.as_ptr() as *const u32) } as usize;
    let row_bytes = count
        .checked_mul(size_of::<MIB_TCPROW_OWNER_PID>())
        .and_then(|n| n.checked_add(4))
        .ok_or("TCP table row count overflowed.")?;
    if count > MAX_ROWS || row_bytes > bytes as usize {
        return Err("TCP table exceeded the safe row limit or was truncated.".into());
    }
    let base = storage.as_ptr() as *const u8;
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        // SAFETY: row_bytes was checked against the returned buffer size.
        let row = unsafe {
            std::ptr::read_unaligned(base.add(4 + index * size_of::<MIB_TCPROW_OWNER_PID>())
                as *const MIB_TCPROW_OWNER_PID)
        };
        out.push(TcpConnection {
            pid: row.dwOwningPid,
            local_address: Ipv4Addr::from(row.dwLocalAddr.to_ne_bytes()).to_string(),
            local_port: u16::from_be(row.dwLocalPort as u16),
            remote_address: Ipv4Addr::from(row.dwRemoteAddr.to_ne_bytes()).to_string(),
            remote_port: u16::from_be(row.dwRemotePort as u16),
            state: if row.dwState == MIB_TCP_STATE_LISTEN as u32 {
                "listen".into()
            } else if row.dwState == MIB_TCP_STATE_ESTAB as u32 {
                "established".into()
            } else if row.dwState == MIB_TCP_STATE_TIME_WAIT as u32 {
                "time-wait".into()
            } else {
                format!("state-{}", row.dwState)
            },
        });
    }
    Ok(out)
}

pub fn process_names(rows: &[Process]) -> HashMap<u32, String> {
    rows.iter().map(|row| (row.pid, row.name.clone())).collect()
}
