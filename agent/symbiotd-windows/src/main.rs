#![cfg(windows)]

mod capture;
#[path = "../../symbiotd/src/geo.rs"]
mod geo;
mod pipe;
mod protocol;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use windows_sys::Win32::System::Services::{
    RegisterServiceCtrlHandlerW, SetServiceStatus, StartServiceCtrlDispatcherW,
    SERVICE_ACCEPT_STOP, SERVICE_CONTROL_STOP, SERVICE_RUNNING, SERVICE_START_PENDING,
    SERVICE_STATUS, SERVICE_STATUS_HANDLE, SERVICE_STOPPED, SERVICE_STOP_PENDING,
    SERVICE_TABLE_ENTRYW, SERVICE_WIN32_OWN_PROCESS,
};

static STOP: AtomicBool = AtomicBool::new(false);
static STATUS_HANDLE: AtomicUsize = AtomicUsize::new(0);
const SERVICE_NAME: &str = "SymbiotAgent";

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain([0]).collect()
}

fn data_dir() -> Result<PathBuf, String> {
    let base = std::env::var_os("PROGRAMDATA").ok_or("PROGRAMDATA is unavailable.")?;
    Ok(PathBuf::from(base).join("Symbiot").join("data"))
}

fn run_agent() -> Result<(), String> {
    let monitor = protocol::Monitor::new(&data_dir()?)?;
    monitor.start();
    service_status(SERVICE_RUNNING, SERVICE_ACCEPT_STOP, 0);
    let result = pipe::serve(monitor.clone(), &STOP);
    monitor.stop();
    result
}

fn service_status(state: u32, accepted: u32, exit_code: u32) {
    let handle = STATUS_HANDLE.load(Ordering::Relaxed) as SERVICE_STATUS_HANDLE;
    if handle.is_null() {
        return;
    }
    let status = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: state,
        dwControlsAccepted: accepted,
        dwWin32ExitCode: exit_code,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: 0,
        dwWaitHint: 0,
    };
    // SAFETY: the registered service handle and status struct remain live.
    unsafe {
        SetServiceStatus(handle, &status);
    }
}

unsafe extern "system" fn control_handler(control: u32) {
    if control == SERVICE_CONTROL_STOP {
        service_status(SERVICE_STOP_PENDING, 0, 0);
        STOP.store(true, Ordering::Relaxed);
        pipe::wake();
    }
}

unsafe extern "system" fn service_main(_argc: u32, _argv: *mut *mut u16) {
    let name = wide(SERVICE_NAME);
    // SAFETY: service name is NUL terminated and callback has static lifetime.
    let handle = unsafe { RegisterServiceCtrlHandlerW(name.as_ptr(), Some(control_handler)) };
    if handle.is_null() {
        return;
    }
    STATUS_HANDLE.store(handle as usize, Ordering::Relaxed);
    service_status(SERVICE_START_PENDING, 0, 0);
    let result = run_agent();
    if let Err(message) = &result {
        eprintln!("Symbiot Agent: {message}");
    }
    service_status(SERVICE_STOPPED, 0, if result.is_ok() { 0 } else { 1 });
}

fn run_service() -> Result<(), String> {
    let mut name = wide(SERVICE_NAME);
    let table = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: name.as_mut_ptr(),
            lpServiceProc: Some(service_main),
        },
        SERVICE_TABLE_ENTRYW {
            lpServiceName: std::ptr::null_mut(),
            lpServiceProc: None,
        },
    ];
    // SAFETY: name and table remain live while the SCM dispatches callbacks.
    if unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) } == 0 {
        return Err(format!(
            "Could not start Windows service dispatcher: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(())
}

fn main() {
    let result = match std::env::args().nth(1).as_deref() {
        Some("--relay") => pipe::relay(),
        Some("--console") => run_agent(),
        Some("--service") => run_service(),
        _ => Err("Usage: symbiotd-windows.exe --service | --console | --relay".into()),
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
