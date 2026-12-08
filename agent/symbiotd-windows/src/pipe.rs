use crate::protocol::Monitor;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::mem::size_of;
use std::os::windows::io::FromRawHandle;
use std::ptr;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use windows_sys::Win32::Foundation::{
    CloseHandle, LocalFree, ERROR_PIPE_CONNECTED, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::{
    Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        SDDL_REVISION_1,
    },
    LookupAccountNameW, SECURITY_ATTRIBUTES,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES,
};

pub const PIPE: &str = r"\\.\pipe\SymbiotAgent";
const MAX_FRAME: u64 = 4 * 1024 * 1024;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

fn operators_sid() -> Result<String, String> {
    let computer = std::env::var("COMPUTERNAME").map_err(|_| "COMPUTERNAME is unavailable.")?;
    let account = wide(&format!("{computer}\\SymbiotOperators"));
    let (mut sid_bytes, mut domain_chars, mut kind) = (0u32, 0u32, 0i32);
    // SAFETY: the first call asks for required sizes. It is expected to fail.
    unsafe {
        LookupAccountNameW(
            ptr::null(),
            account.as_ptr(),
            ptr::null_mut(),
            &mut sid_bytes,
            ptr::null_mut(),
            &mut domain_chars,
            &mut kind,
        );
    }
    if sid_bytes == 0 || sid_bytes > 1024 || domain_chars > 512 {
        return Err("The SymbiotOperators local group is missing. Run the installer first.".into());
    }
    let mut sid = vec![0u32; (sid_bytes as usize + 3) / 4];
    let mut domain = vec![0u16; domain_chars as usize];
    // SAFETY: the SID and domain buffers have the lengths requested above.
    if unsafe {
        LookupAccountNameW(
            ptr::null(),
            account.as_ptr(),
            sid.as_mut_ptr().cast(),
            &mut sid_bytes,
            domain.as_mut_ptr(),
            &mut domain_chars,
            &mut kind,
        )
    } == 0
    {
        return Err(format!(
            "Could not resolve SymbiotOperators: {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut result = ptr::null_mut();
    // SAFETY: LookupAccountNameW filled a valid SID. Windows allocates result.
    if unsafe { ConvertSidToStringSidW(sid.as_mut_ptr().cast(), &mut result) } == 0 {
        return Err(format!(
            "Could not format group SID: {}",
            std::io::Error::last_os_error()
        ));
    }
    let mut len = 0usize;
    // SAFETY: ConvertSidToStringSidW returns a NUL-terminated string.
    while len < 256 && unsafe { *result.add(len) } != 0 {
        len += 1;
    }
    let text = if len == 256 {
        Err("Group SID is too long.".into())
    } else {
        Ok(String::from_utf16_lossy(unsafe {
            std::slice::from_raw_parts(result, len)
        }))
    };
    unsafe {
        LocalFree(result.cast());
    }
    text
}

struct PipeSecurity {
    descriptor: *mut core::ffi::c_void,
    attrs: SECURITY_ATTRIBUTES,
}
impl PipeSecurity {
    fn new() -> Result<Self, String> {
        let sid = operators_sid()?;
        // Only LocalSystem and the explicitly installed local operator group
        // may access the pipe. A standard user's Administrators SID may be
        // disabled by UAC, so the installer adds the user to this group.
        let sddl = wide(&format!("D:P(A;;GA;;;SY)(A;;GRGW;;;{sid})"));
        let mut descriptor = ptr::null_mut();
        // SAFETY: sddl is NUL terminated; Windows allocates descriptor.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                ptr::null_mut(),
            )
        } == 0
        {
            return Err(format!(
                "Could not create pipe ACL: {}",
                std::io::Error::last_os_error()
            ));
        }
        let attrs = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        Ok(Self { descriptor, attrs })
    }
}
impl Drop for PipeSecurity {
    fn drop(&mut self) {
        unsafe {
            LocalFree(self.descriptor);
        }
    }
}

pub fn serve(monitor: Arc<Monitor>, stop: &AtomicBool) -> Result<(), String> {
    let security = PipeSecurity::new()?;
    let name = wide(PIPE);
    let mut first = true;
    while !stop.load(Ordering::Relaxed) {
        let mode = PIPE_ACCESS_DUPLEX
            | if first {
                FILE_FLAG_FIRST_PIPE_INSTANCE
            } else {
                0
            };
        // SAFETY: name and security attrs remain alive through this call.
        let handle = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                mode,
                PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                64 * 1024,
                64 * 1024,
                0,
                &security.attrs,
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(format!(
                "Could not create Agent pipe: {}",
                std::io::Error::last_os_error()
            ));
        }
        first = false;
        // SAFETY: handle is a live named-pipe server instance.
        let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) } != 0
            || std::io::Error::last_os_error().raw_os_error() == Some(ERROR_PIPE_CONNECTED as i32);
        if !connected {
            unsafe {
                CloseHandle(handle);
            }
            if stop.load(Ordering::Relaxed) {
                break;
            }
            continue;
        }
        if stop.load(Ordering::Relaxed) {
            unsafe {
                CloseHandle(handle);
            }
            break;
        }
        // SAFETY: ownership of this valid handle transfers to File.
        let file = unsafe { File::from_raw_handle(handle) };
        let monitor = Arc::clone(&monitor);
        std::thread::spawn(move || {
            let _ = handle_client(file, &monitor);
        });
    }
    Ok(())
}

fn handle_client(mut writer: File, monitor: &Monitor) -> Result<(), String> {
    let reader = writer.try_clone().map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(reader);
    let mut hello = false;
    loop {
        let mut line = String::new();
        let bytes = reader
            .by_ref()
            .take(MAX_FRAME + 1)
            .read_line(&mut line)
            .map_err(|e| e.to_string())?;
        if bytes == 0 || bytes as u64 > MAX_FRAME {
            break;
        }
        let request = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(_) => {
                let error = serde_json::json!({"jsonrpc":"2.0","id":null,
                    "error":{"code":"INVALID_JSON","message":"Invalid JSON-RPC frame."}});
                writeln!(writer, "{error}").map_err(|e| e.to_string())?;
                continue;
            }
        };
        let reply = monitor.handle(&request, &mut hello);
        writeln!(writer, "{reply}")
            .and_then(|_| writer.flush())
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn wake() {
    let _ = OpenOptions::new().read(true).write(true).open(PIPE);
}

pub fn relay() -> Result<(), String> {
    let mut pipe = OpenOptions::new()
        .read(true)
        .write(true)
        .open(PIPE)
        .map_err(|e| format!("Could not reach local Agent pipe: {e}"))?;
    let mut reader = pipe.try_clone().map_err(|e| e.to_string())?;
    let outgoing = std::thread::spawn(move || std::io::copy(&mut std::io::stdin(), &mut pipe));
    // The marker is printed only after authenticated pipe access succeeds.
    println!("SYMBIOT_RELAY_READY");
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    std::io::copy(&mut reader, &mut std::io::stdout()).map_err(|e| e.to_string())?;
    let _ = outgoing.join();
    Ok(())
}
