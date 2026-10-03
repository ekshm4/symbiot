//! S5 App side — the half of `02-backend/01-agent-connections/agent-client`
//! the spike needs: connect to the Agent's Unix socket, do the handshake, and
//! push the live stream into the webview.
//!
//! Throwaway spike code. See ../../RESULT.md.
//!
//! The one design decision worth recording, because it is the answer to half
//! the spike question: events are **batched in Rust and emitted once per
//! frame-ish interval**, not forwarded one IPC message per event. At 1,000
//! events/s, one `emit` per event is 1,000 IPC round trips and 1,000 JS
//! callbacks per second, and the webview spends its time in the bridge rather
//! than rendering. The batching interval is a knob so the cost of getting this
//! wrong is measurable rather than assumed (`--emit-ms`, default 16).

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default)]
struct Shared {
    /// Events parsed off the socket, waiting to be handed to the webview.
    pending: Mutex<Vec<serde_json::Value>>,
    received: AtomicU64,
    emitted: AtomicU64,
    batches: AtomicU64,
}

#[derive(Serialize)]
struct Boot {
    destinations: serde_json::Value,
    home: serde_json::Value,
    geo_present: bool,
}

fn opt(key: &str, default: &str) -> String {
    let a: Vec<String> = std::env::args().collect();
    a.iter()
        .position(|x| x == &format!("--{key}"))
        .and_then(|i| a.get(i + 1))
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

/// Send one JSON-RPC request and read replies until the one with this id lands,
/// so a notification arriving mid-handshake does not desynchronise us.
fn call(
    w: &mut UnixStream,
    r: &mut BufReader<UnixStream>,
    id: u64,
    method: &str,
    params: &str,
) -> Result<serde_json::Value, String> {
    let req = format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#
    );
    writeln!(w, "{req}").map_err(|e| e.to_string())?;
    w.flush().map_err(|e| e.to_string())?;
    let mut line = String::new();
    loop {
        line.clear();
        let n = r.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 {
            return Err(format!("agent closed during {method}"));
        }
        let v: serde_json::Value = match serde_json::from_str(line.trim()) {
            Ok(v) => v,
            Err(_) => continue,
        };
        if v.get("id").and_then(|x| x.as_u64()) == Some(id) {
            if let Some(e) = v.get("error") {
                return Err(format!("{method}: {e}"));
            }
            return Ok(v.get("result").cloned().unwrap_or(serde_json::Value::Null));
        }
    }
}

#[tauri::command]
fn s5_connect(app: AppHandle, state: State<Arc<Shared>>, rate: u64, endpoints: u64) -> Result<Boot, String> {
    let path = opt("socket", "/tmp/s5-agent.sock");
    let emit_ms: u64 = opt("emit-ms", "16").parse().unwrap_or(16);

    let sock = UnixStream::connect(&path).map_err(|e| format!("connect {path}: {e}"))?;
    let mut w = sock.try_clone().map_err(|e| e.to_string())?;
    let mut r = BufReader::new(sock);

    // Contract §4: nothing before system.hello.
    let hello = call(
        &mut w,
        &mut r,
        1,
        "system.hello",
        r#"{"client":"symbiot-app","client_version":"0.0.0-spike","protocol":"1.0","features":["subscriptions"]}"#,
    )?;
    if hello.get("protocol").and_then(|p| p.as_str()) != Some("1.0") {
        return Err("PROTOCOL_VERSION".into());
    }

    let geo = call(&mut w, &mut r, 2, "geo.status", "{}")?;
    let geo_present = geo.get("database_present").and_then(|b| b.as_bool()).unwrap_or(false);
    let home = geo.get("home_city").cloned().unwrap_or(serde_json::Value::Null);

    let dests = call(
        &mut w,
        &mut r,
        3,
        "destinations.list",
        &format!(r#"{{"limit":{endpoints}}}"#),
    )?;
    let destinations = dests.get("destinations").cloned().unwrap_or(serde_json::json!([]));

    call(
        &mut w,
        &mut r,
        4,
        "events.subscribe",
        &format!(r#"{{"categories":["network"],"rate_hint":{rate}}}"#),
    )?;

    // Reader thread: parse lines, push into `pending`. Never touches the webview.
    {
        let shared = state.inner().clone();
        std::thread::spawn(move || {
            let mut line = String::new();
            loop {
                line.clear();
                match r.read_line(&mut line) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let v: serde_json::Value = match serde_json::from_str(line.trim()) {
                    Ok(v) => v,
                    Err(_) => continue,
                };
                match v.get("method").and_then(|m| m.as_str()) {
                    Some("events.event") => {
                        if let Some(p) = v.get("params") {
                            shared.received.fetch_add(1, Ordering::Relaxed);
                            if let Ok(mut g) = shared.pending.lock() {
                                g.push(p.clone());
                            }
                        }
                    }
                    Some("events.done") => break,
                    _ => {}
                }
            }
            eprintln!(
                "reader finished: {} events received",
                shared.received.load(Ordering::Relaxed)
            );
        });
    }

    // Emitter thread: one IPC message per interval carrying everything queued.
    {
        let shared = state.inner().clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_millis(emit_ms.max(1)));
            let batch = match shared.pending.lock() {
                Ok(mut g) if !g.is_empty() => std::mem::take(&mut *g),
                _ => continue,
            };
            shared.emitted.fetch_add(batch.len() as u64, Ordering::Relaxed);
            shared.batches.fetch_add(1, Ordering::Relaxed);
            if app.emit("s5://events", batch).is_err() {
                break;
            }
        });
    }

    eprintln!("connected to {path}; batching every {emit_ms} ms");
    Ok(Boot { destinations, home, geo_present })
}

/// The webview hands its summary line back so it lands in the run log next to
/// the agent's own output, rather than only in a devtools console.
#[tauri::command]
fn s5_report(state: State<Arc<Shared>>, line: String) {
    println!("{line}");
    println!(
        "S5_BRIDGE {{\"received\":{},\"emitted\":{},\"batches\":{},\"emit_ms_arg\":\"{}\"}}",
        state.received.load(Ordering::Relaxed),
        state.emitted.load(Ordering::Relaxed),
        state.batches.load(Ordering::Relaxed),
        opt("emit-ms", "16"),
    );
    use std::io::Write as _;
    let _ = std::io::stdout().flush();
}

fn main() {
    let shared = Arc::new(Shared::default());
    let t0 = Instant::now();
    tauri::Builder::default()
        .manage(shared)
        .invoke_handler(tauri::generate_handler![s5_connect, s5_report])
        .setup(move |app| {
            // Startup to first window, for the runtime budget's sake.
            eprintln!("S5_STARTUP_MS {}", t0.elapsed().as_millis());
            let _ = app.get_webview_window("main");
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("tauri run");
}
