use crate::store::ModuleStore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    os::unix::{io::AsRawFd, net::UnixStream},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
pub const MAX_CONTAINERS: usize = 1000;
pub const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const READ_TIMEOUT: Duration = Duration::from_secs(1);
const TOTAL_TIMEOUT: Duration = Duration::from_secs(3);
const KEY: &str = "active";
fn decode_chunks(input: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut pos = 0;
    loop {
        let end = input[pos..]
            .windows(2)
            .position(|w| w == b"\r\n")
            .map(|n| pos + n)
            .ok_or("Malformed Docker chunk header")?;
        let line =
            std::str::from_utf8(&input[pos..end]).map_err(|_| "Malformed Docker chunk size")?;
        let n = usize::from_str_radix(line.split(';').next().unwrap_or("").trim(), 16)
            .map_err(|_| "Malformed Docker chunk size")?;
        pos = end + 2;
        if n == 0 {
            return Ok(out);
        }
        if out.len().saturating_add(n) > MAX_RESPONSE_BYTES || pos + n + 2 > input.len() {
            return Err("Docker response is incomplete or exceeds the 2 MiB limit".into());
        }
        out.extend_from_slice(&input[pos..pos + n]);
        pos += n;
        if &input[pos..pos + 2] != b"\r\n" {
            return Err("Malformed Docker chunk terminator".into());
        }
        pos += 2;
    }
}
fn request(socket: &Path) -> Result<Vec<Value>, String> {
    let mut stream = UnixStream::connect(socket)
        .map_err(|e| format!("Docker daemon unavailable at local socket: {e}"))?;
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(READ_TIMEOUT))
        .map_err(|e| e.to_string())?;
    stream.write_all(b"GET /v1.41/containers/json?all=1&limit=1001 HTTP/1.1\r\nHost: docker\r\nConnection: close\r\n\r\n").map_err(|e|format!("Docker request failed: {e}"))?;
    let started = Instant::now();
    let mut bytes = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        if started.elapsed() > TOTAL_TIMEOUT {
            return Err("Docker inventory request exceeded the 3 second limit".into());
        }
        match stream.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if bytes.len() + n > MAX_RESPONSE_BYTES + 16 * 1024 {
                    return Err("Docker response exceeds the 2 MiB limit".into());
                }
                bytes.extend_from_slice(&buf[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("Docker inventory read failed: {e}")),
        }
    }
    let split = bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("Malformed Docker HTTP response")?;
    let head = std::str::from_utf8(&bytes[..split]).map_err(|_| "Malformed Docker HTTP headers")?;
    let status = head.lines().next().unwrap_or("");
    if !status.split_whitespace().nth(1).is_some_and(|s| s == "200") {
        return Err(format!(
            "Docker daemon returned {}",
            status
                .split_whitespace()
                .nth(1)
                .unwrap_or("an invalid status")
        ));
    }
    let body = &bytes[split + 4..];
    let payload = if head.lines().any(|l| {
        l.to_ascii_lowercase().starts_with("transfer-encoding:")
            && l.to_ascii_lowercase().contains("chunked")
    }) {
        decode_chunks(body)?
    } else {
        let expected = head.lines().find_map(|l| {
            l.to_ascii_lowercase()
                .strip_prefix("content-length:")
                .and_then(|v| v.trim().parse::<usize>().ok())
        });
        if let Some(n) = expected {
            if n > MAX_RESPONSE_BYTES || body.len() < n {
                return Err("Docker response is incomplete or exceeds the 2 MiB limit".into());
            }
            body[..n].to_vec()
        } else {
            body.to_vec()
        }
    };
    let raw: Value =
        serde_json::from_slice(&payload).map_err(|_| "Docker returned invalid container JSON")?;
    let rows = raw
        .as_array()
        .ok_or("Docker container response is not a list")?;
    let mut out = Vec::new();
    for row in rows.iter().take(MAX_CONTAINERS + 1) {
        let id = row["Id"].as_str().ok_or("Docker container has no ID")?;
        if id.is_empty() || id.len() > 128 {
            return Err("Docker returned an invalid container ID".into());
        }
        let name = row["Names"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim_start_matches('/');
        let image = row["Image"].as_str().unwrap_or("");
        let state = row["State"].as_str().unwrap_or("unknown");
        let created = row["Created"].as_i64().unwrap_or(0);
        out.push(json!({"id":id,"name":name.chars().take(256).collect::<String>(),"image":image.chars().take(256).collect::<String>(),"state":state.chars().take(32).collect::<String>(),"created":created}));
    }
    Ok(out)
}
pub fn reconcile_with_socket(
    store: &ModuleStore<'_>,
    socket: &Path,
    gap_detected: bool,
    now: &str,
) -> Result<Value, String> {
    let rows = request(socket)?;
    let truncated = rows.len() > MAX_CONTAINERS;
    let mut current = BTreeMap::new();
    for row in rows.into_iter().take(MAX_CONTAINERS) {
        let id = row["id"].as_str().unwrap_or("").to_owned();
        if current.insert(id, row).is_some() {
            return Err("Docker returned duplicate container IDs".into());
        }
    }
    let prior = store.get(KEY).map_err(|e| e.to_string())?;
    let old = prior
        .as_ref()
        .and_then(|v| v["containers"].as_object())
        .cloned()
        .unwrap_or_default();
    let mut added = 0;
    let mut changed = 0;
    let mut removed = 0;
    for (id, row) in &current {
        match old.get(id) {
            None => added += 1,
            Some(prev) if prev != row => changed += 1,
            _ => {}
        }
    }
    for id in old.keys() {
        if !current.contains_key(id) {
            removed += 1;
        }
    }
    let bytes = serde_json::to_vec(&current).map_err(|e| e.to_string())?;
    let generation = format!("sha256:{:x}", Sha256::digest(bytes));
    let first = prior.is_none();
    let prior_uncertain = prior.as_ref().is_some_and(|v| v["uncertain"] == true);
    let unresolved_gap = (first && gap_detected) || truncated;
    let complete = !truncated;
    let uncertain = !complete || unresolved_gap;
    let reconciled = !first && (gap_detected || prior_uncertain) && complete;
    if complete {
        store.put(KEY,&json!({"generation":generation,"observed_at":now,"containers":current,"uncertain":unresolved_gap,"count":current.len()})).map_err(|e|e.to_string())?;
    } else if let Some(mut previous) = prior.clone() {
        previous["uncertain"] = json!(true);
        previous["last_attempt_at"] = json!(now);
        store.put(KEY, &previous).map_err(|e| e.to_string())?;
    }
    Ok(
        json!({"available":true,"daemon_available":true,"generation":if complete{generation}else{prior.as_ref().and_then(|v|v["generation"].as_str()).unwrap_or("").to_string()},"observed_at":now,"status":if uncertain{"incomplete"}else if reconciled{"reconciled_after_gap"}else{"complete"},"uncertain":uncertain,"gap_detected":gap_detected,"gap_reconciled":reconciled,"source_completeness":if complete{"complete"}else{"incomplete"},"counts":{"observed":current.len(),"added":added,"changed":changed,"removed":removed},"limits":{"max_containers":MAX_CONTAINERS,"max_response_bytes":MAX_RESPONSE_BYTES,"timeout_ms":TOTAL_TIMEOUT.as_millis()},"continuous_watching":store.get(WATCH_KEY).ok().flatten().is_some_and(|v|v["continuous_watching"]==true)}),
    )
}
fn sockets() -> Vec<String> {
    let mut v = vec!["/var/run/docker.sock".to_string()];
    let uid = unsafe { libc::geteuid() };
    v.push(format!("/run/user/{uid}/docker.sock"));
    v
}
pub fn reconcile(store: &ModuleStore<'_>, gap_detected: bool, now: &str) -> Result<Value, String> {
    let mut errors = Vec::new();
    for socket in sockets() {
        let p = Path::new(&socket);
        if !p.exists() {
            continue;
        }
        match reconcile_with_socket(store, p, gap_detected, now) {
            Ok(v) => return Ok(v),
            Err(e) => errors.push(e),
        }
    }
    let message = errors.first().cloned().unwrap_or_else(|| {
        "Docker daemon is unavailable; no local Docker socket was found.".into()
    });
    if let Some(mut previous) = store.get(KEY).map_err(|e| e.to_string())? {
        previous["uncertain"] = json!(true);
        previous["last_attempt_at"] = json!(now);
        previous["last_error"] = json!(message);
        store.put(KEY, &previous).map_err(|e| e.to_string())?;
    }
    Err(message)
}
pub fn stop_watching(store: &ModuleStore<'_>) -> Result<Value, String> {
    let previous = store.get(KEY).map_err(|e| e.to_string())?;
    store.delete(KEY).map_err(|e| e.to_string())?;
    store.delete(WATCH_KEY).map_err(|e| e.to_string())?;
    Ok(json!({"stopped":true,"generation":previous.as_ref().and_then(|v|v["generation"].as_str())}))
}
pub fn status(store: &ModuleStore<'_>) -> Result<Value, String> {
    let daemon_available = sockets().iter().any(|p| UnixStream::connect(p).is_ok());
    match store.get(KEY).map_err(|e| e.to_string())? {
        Some(v) => Ok(
            json!({"available":true,"daemon_available":daemon_available,"generation":v["generation"],"observed_at":v["observed_at"],"count":v["count"],"uncertain":v["uncertain"]==true||!daemon_available,"continuous_watching":store.get(WATCH_KEY).ok().flatten().is_some_and(|w|w["continuous_watching"]==true),"watcher_error":store.get(WATCH_KEY).ok().flatten().and_then(|w|w["error"].as_str().map(str::to_owned)),"last_error":v["last_error"]}),
        ),
        None => Ok(
            json!({"available":false,"daemon_available":daemon_available,"uncertain":true,"count":0,"continuous_watching":store.get(WATCH_KEY).ok().flatten().is_some_and(|v|v["continuous_watching"]==true),"watcher_error":store.get(WATCH_KEY).ok().flatten().and_then(|v|v["error"].as_str().map(str::to_owned))}),
        ),
    }
}

const WATCH_KEY: &str = "watcher";
const MAX_EVENT_HEADERS: usize = 32 * 1024;
const MAX_EVENT_FRAME: usize = 1024 * 1024;
const MIN_EVENT_RECONCILE: Duration = Duration::from_secs(1);
struct EventStream {
    stream: UnixStream,
    bytes: Vec<u8>,
    json: Vec<u8>,
    chunked: bool,
}
fn connect_events(path: &Path, stopping: &AtomicBool) -> Result<EventStream, String> {
    let mut stream =
        UnixStream::connect(path).map_err(|e| format!("Docker events socket unavailable: {e}"))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(1)))
        .map_err(|e| e.to_string())?;
    let request = b"GET /v1.41/events?filters=%7B%22type%22%3A%5B%22container%22%5D%7D HTTP/1.1\r\nHost: docker\r\nConnection: keep-alive\r\n\r\n";
    stream
        .write_all(request)
        .map_err(|e| format!("Docker events request failed: {e}"))?;
    stream.set_nonblocking(true).map_err(|e| e.to_string())?;
    let mut all = Vec::new();
    let split = loop {
        if stopping.load(Ordering::Relaxed) {
            return Err("Docker event watcher stopping".into());
        }
        if let Some(i) = all.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if all.len() > MAX_EVENT_HEADERS {
            return Err("Docker event headers exceed the 32 KiB limit".into());
        }
        if let Some(bytes) = read_ready(&mut stream)? {
            all.extend(bytes);
        }
    };
    let header =
        std::str::from_utf8(&all[..split]).map_err(|_| "Docker returned invalid event headers")?;
    let code = header
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .unwrap_or("");
    if code != "200" {
        return Err(format!("Docker event stream returned HTTP {code}"));
    }
    let chunked = header.lines().any(|l| {
        l.to_ascii_lowercase().starts_with("transfer-encoding:")
            && l.to_ascii_lowercase().contains("chunked")
    });
    if !chunked
        && !header.lines().any(|l| {
            l.to_ascii_lowercase().starts_with("content-type:")
                && l.to_ascii_lowercase().contains("json")
        })
    {
        return Err("Docker event stream did not declare a JSON response".into());
    }
    Ok(EventStream {
        stream,
        bytes: all[split + 4..].to_vec(),
        json: Vec::new(),
        chunked,
    })
}
fn read_ready(stream: &mut UnixStream) -> Result<Option<Vec<u8>>, String> {
    let mut pfd = libc::pollfd {
        fd: stream.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let rc = unsafe { libc::poll(&mut pfd, 1, 500) };
    if rc < 0 {
        let e = std::io::Error::last_os_error();
        if e.kind() == std::io::ErrorKind::Interrupted {
            return Ok(None);
        }
        return Err(format!("Docker event poll failed: {e}"));
    }
    if rc == 0 {
        return Ok(None);
    }
    if pfd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 {
        return Err("Docker event connection closed".into());
    }
    let mut b = [0u8; 8192];
    match stream.read(&mut b) {
        Ok(0) => Err("Docker event connection closed".into()),
        Ok(n) => Ok(Some(b[..n].to_vec())),
        Err(e)
            if e.kind() == std::io::ErrorKind::WouldBlock
                || e.kind() == std::io::ErrorKind::Interrupted =>
        {
            Ok(None)
        }
        Err(e) => Err(format!("Docker event read failed: {e}")),
    }
}
fn next_chunk(bytes: &mut Vec<u8>) -> Result<Option<Vec<u8>>, String> {
    let Some(end) = bytes.windows(2).position(|w| w == b"\r\n") else {
        return Ok(None);
    };
    let size = std::str::from_utf8(&bytes[..end]).map_err(|_| "Invalid Docker event chunk size")?;
    let n = usize::from_str_radix(size.split(';').next().unwrap_or("").trim(), 16)
        .map_err(|_| "Invalid Docker event chunk size")?;
    if n == 0 {
        return Err("Docker event stream ended".into());
    }
    if n > MAX_EVENT_FRAME {
        return Err("Docker event frame exceeds the 1 MiB limit".into());
    }
    if bytes.len() < end + 2 + n + 2 {
        return Ok(None);
    }
    if &bytes[end + 2 + n..end + 2 + n + 2] != b"\r\n" {
        return Err("Malformed Docker event chunk terminator".into());
    }
    let payload = bytes[end + 2..end + 2 + n].to_vec();
    bytes.drain(..end + 2 + n + 2);
    Ok(Some(payload))
}
fn has_container_event(stream: &mut EventStream, received: &[u8]) -> Result<bool, String> {
    stream.bytes.extend_from_slice(received);
    if stream.bytes.len() > MAX_EVENT_FRAME + 64 * 1024 {
        return Err("Docker event receive buffer exceeded its limit".into());
    }
    let mut payload = Vec::new();
    if stream.chunked {
        while let Some(chunk) = next_chunk(&mut stream.bytes)? {
            payload.extend(chunk);
        }
    } else {
        payload.append(&mut stream.bytes);
    }
    if payload.is_empty() {
        return Ok(false);
    }
    stream.json.extend(payload);
    if stream.json.len() > MAX_EVENT_FRAME {
        return Err("Docker event JSON exceeds the 1 MiB limit".into());
    }
    let mut saw = false;
    while let Some(end) = stream.json.iter().position(|b| *b == b'\n') {
        let mut line = stream.json.drain(..=end).collect::<Vec<_>>();
        line.pop();
        if line.last() == Some(&b'\r') {
            line.pop();
        }
        if line.is_empty() {
            continue;
        }
        let event: Value = serde_json::from_slice(&line)
            .map_err(|_| "Docker event stream contained invalid JSON")?;
        if event["Type"].as_str() == Some("container") && event["Action"].as_str().is_some() {
            saw = true;
        }
    }
    Ok(saw)
}
fn store_watcher_state(
    store: &Arc<Mutex<crate::store::EventStore>>,
    active: bool,
    error: Option<&str>,
) {
    if let Ok(guard) = store.lock() {
        let module = guard.module("docker.inventory");
        let state = json!({"continuous_watching":active,"error":error});
        if module.get(WATCH_KEY).ok().flatten().as_ref() != Some(&state) {
            eprintln!(
                "symbiotd: Docker event watcher {}{}",
                if active { "active" } else { "inactive" },
                error.map(|e| format!(": {e}")).unwrap_or_default()
            );
            let _ = module.put(WATCH_KEY, &state);
        }
    }
}
fn mark_uncertain(store: &Arc<Mutex<crate::store::EventStore>>, message: &str) {
    if let Ok(guard) = store.lock() {
        let module = guard.module("docker.inventory");
        if let Ok(Some(mut value)) = module.get(KEY) {
            value["uncertain"] = json!(true);
            value["last_error"] = json!(message);
            value["last_attempt_at"] = json!(crate::normalize::now_rfc3339());
            let _ = module.put(KEY, &value);
        }
    }
}
fn audit_gap(
    write: &Arc<Mutex<crate::writeapi::WriteState>>,
    store: &Arc<Mutex<crate::store::EventStore>>,
    report: &Value,
) {
    let now = report["observed_at"].as_str().unwrap_or("").to_owned();
    let Ok(mut state) = write.lock() else {
        eprintln!("symbiotd: cannot lock audit state for Docker watcher gap");
        return;
    };
    let record=state.audit.append("docker.event_gap_reconcile",report["generation"].as_str().unwrap_or(""),"system:docker-watcher",&now,json!({"status":report["status"],"uncertain":report["uncertain"],"counts":report["counts"],"source":"docker-events"}));
    let Ok(store) = store.lock() else {
        eprintln!("symbiotd: cannot lock storage to persist Docker watcher audit");
        return;
    };
    if let Err(e) = store.insert_audit(record["id"].as_str().unwrap_or(""), &now, &record) {
        eprintln!("symbiotd: could not persist Docker watcher gap audit: {e}");
    }
}
fn reconcile_watcher(
    store: &Arc<Mutex<crate::store::EventStore>>,
    write: &Arc<Mutex<crate::writeapi::WriteState>>,
    socket: &Path,
    gap: bool,
) -> Result<Value, String> {
    let report = {
        let guard = store.lock().map_err(|_| "Agent storage lock is poisoned")?;
        reconcile_with_socket(
            &guard.module("docker.inventory"),
            socket,
            gap,
            &crate::normalize::now_rfc3339(),
        )?
    };
    if gap {
        audit_gap(write, store, &report);
    }
    Ok(report)
}
pub fn run_watcher(
    store: Arc<Mutex<crate::store::EventStore>>,
    write: Arc<Mutex<crate::writeapi::WriteState>>,
    stopping: Arc<AtomicBool>,
) {
    run_watcher_with_sockets(
        store,
        write,
        stopping,
        sockets().into_iter().map(PathBuf::from).collect(),
    );
}
fn run_watcher_with_sockets(
    store: Arc<Mutex<crate::store::EventStore>>,
    write: Arc<Mutex<crate::writeapi::WriteState>>,
    stopping: Arc<AtomicBool>,
    socket_paths: Vec<PathBuf>,
) {
    store_watcher_state(&store, false, None);
    let mut backoff = Duration::from_secs(1);
    while !stopping.load(Ordering::Relaxed) {
        let baseline = store
            .lock()
            .ok()
            .and_then(|g| g.module("docker.inventory").get(KEY).ok().flatten())
            .is_some();
        if !baseline {
            store_watcher_state(&store, false, None);
            thread::sleep(Duration::from_millis(500));
            continue;
        }
        let mut connected = None;
        let mut last_error = None;
        for candidate in &socket_paths {
            let path = candidate.as_path();
            if !path.exists() {
                continue;
            }
            match connect_events(path, &stopping) {
                Ok(stream) => {
                    connected = Some((candidate.clone(), stream));
                    break;
                }
                Err(e) => last_error = Some(e),
            }
        }
        let Some((path, mut stream)) = connected else {
            let message = last_error.unwrap_or_else(|| "Docker event socket is unavailable".into());
            store_watcher_state(&store, false, Some(&message));
            mark_uncertain(&store, &message);
            thread::sleep(backoff);
            backoff = (backoff * 2).min(Duration::from_secs(30));
            continue;
        };
        let socket = path;
        backoff = Duration::from_secs(1);
        store_watcher_state(&store, true, None);
        eprintln!(
            "symbiotd: watching local Docker events on {}",
            socket.display()
        );
        if let Err(e) = reconcile_watcher(&store, &write, &socket, true) {
            store_watcher_state(&store, false, Some(&e));
            mark_uncertain(&store, &e);
        }
        let mut failed = None;
        let mut last_reconcile = Instant::now();
        let mut reconcile_pending = false;
        let buffered_event = has_container_event(&mut stream, &[]).unwrap_or(false);
        if buffered_event {
            reconcile_pending = true;
        }
        while !stopping.load(Ordering::Relaxed) {
            let still_baseline = store
                .lock()
                .ok()
                .and_then(|g| g.module("docker.inventory").get(KEY).ok().flatten())
                .is_some();
            if !still_baseline {
                break;
            }
            match read_ready(&mut stream.stream) {
                Ok(None) => {
                    if reconcile_pending && last_reconcile.elapsed() >= MIN_EVENT_RECONCILE {
                        if let Err(e) = reconcile_watcher(&store, &write, &socket, false) {
                            failed = Some(e);
                            break;
                        }
                        last_reconcile = Instant::now();
                        reconcile_pending = false;
                    }
                    continue;
                }
                Err(e) => {
                    failed = Some(e);
                    break;
                }
                Ok(Some(bytes)) => match has_container_event(&mut stream, &bytes) {
                    Ok(false) => {}
                    Ok(true) => {
                        reconcile_pending = true;
                        if last_reconcile.elapsed() >= MIN_EVENT_RECONCILE {
                            if let Err(e) = reconcile_watcher(&store, &write, &socket, false) {
                                failed = Some(e);
                                break;
                            }
                            last_reconcile = Instant::now();
                            reconcile_pending = false;
                        }
                    }
                    Err(e) => {
                        failed = Some(e);
                        break;
                    }
                },
            }
        }
        if stopping.load(Ordering::Relaxed) {
            break;
        }
        let message = failed.unwrap_or_else(|| "Docker event baseline was cleared".into());
        store_watcher_state(&store, false, Some(&message));
        mark_uncertain(&store, &message);
        thread::sleep(backoff);
        backoff = (backoff * 2).min(Duration::from_secs(30));
    }
    store_watcher_state(&store, false, None);
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{os::unix::net::UnixListener, thread};
    fn store(tag: &str) -> (std::path::PathBuf, crate::store::EventStore) {
        let d = std::env::temp_dir().join(format!(
            "symbiot-docker-reconcile-{tag}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let st = crate::store::EventStore::open(&d.join("agent.db"), &"f".repeat(64)).unwrap();
        (d, st)
    }
    fn serve(path: std::path::PathBuf, body: String) -> thread::JoinHandle<()> {
        let _ = std::fs::remove_file(&path);
        let l = UnixListener::bind(path).unwrap();
        thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut req = [0u8; 4096];
            let _ = s.read(&mut req);
            write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            )
            .unwrap();
        })
    }
    fn row(id: &str, name: &str, state: &str) -> Value {
        json!({"Id":id,"Names":[format!("/{name}")],"Image":"sample:latest","State":state,"Created":1,"Command":"secret-like command not retained","Labels":{"secret":"not retained"}})
    }
    #[test]
    fn docker_chunked_event_parser_extracts_container_events() {
        let (stream, _peer) = UnixStream::pair().unwrap();
        let mut parser = EventStream {
            stream,
            bytes: Vec::new(),
            json: Vec::new(),
            chunked: true,
        };
        let payload =
            (json!({"Type":"container","Action":"start"}).to_string() + "\n").into_bytes();
        let mut frame = format!("{:x}\r\n", payload.len()).into_bytes();
        frame.extend_from_slice(&payload);
        frame.extend_from_slice(b"\r\n");
        let cut = frame.len() / 2;
        assert!(!has_container_event(&mut parser, &frame[..cut]).unwrap());
        assert!(has_container_event(&mut parser, &frame[cut..]).unwrap());
    }
    #[test]
    fn docker_events_trigger_bounded_snapshot_and_gap_audit() {
        let (dir, event_store) = store("events-watcher");
        let socket = dir.join("docker.sock");
        event_store
            .module("docker.inventory")
            .put(
                KEY,
                &json!({"generation":"seed","containers":{},"count":0,"uncertain":false}),
            )
            .unwrap();
        let listener = UnixListener::bind(&socket).unwrap();
        let server = thread::spawn(move || {
            let (mut events, _) = listener.accept().unwrap();
            let mut request = [0u8; 4096];
            let _ = events.read(&mut request);
            events.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: keep-alive\r\n\r\n").unwrap();
            let (mut first, _) = listener.accept().unwrap();
            let _ = first.read(&mut request);
            let body1 = json!([row("one", "one", "running")]).to_string();
            write!(
                first,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body1.len(),
                body1
            )
            .unwrap();
            drop(first);
            let payload =
                (json!({"Type":"container","Action":"start"}).to_string() + "\n").into_bytes();
            write!(events, "{:x}\r\n", payload.len()).unwrap();
            events.write_all(&payload).unwrap();
            events.write_all(b"\r\n").unwrap();
            let (mut second, _) = listener.accept().unwrap();
            let _ = second.read(&mut request);
            let body2 =
                json!([row("one", "one", "running"), row("two", "two", "running")]).to_string();
            write!(
                second,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body2.len(),
                body2
            )
            .unwrap();
            drop(second);
            thread::sleep(Duration::from_secs(3));
        });
        let shared = Arc::new(Mutex::new(event_store));
        let write_state = Arc::new(Mutex::new(crate::writeapi::WriteState::default()));
        let stopping = Arc::new(AtomicBool::new(false));
        let worker = {
            let s = shared.clone();
            let w = write_state.clone();
            let stop = stopping.clone();
            let p = socket.clone();
            thread::spawn(move || run_watcher_with_sockets(s, w, stop, vec![p]))
        };
        let started = std::time::Instant::now();
        let mut observed = false;
        let mut watcher_was_live = false;
        while started.elapsed() < Duration::from_secs(5) {
            let guard = shared.lock().unwrap();
            let module = guard.module("docker.inventory");
            let state = status(&module).unwrap();
            watcher_was_live |= state["continuous_watching"] == true;
            observed = state["count"] == 2;
            drop(guard);
            if observed {
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        stopping.store(true, Ordering::Relaxed);
        worker.join().unwrap();
        server.join().unwrap();
        assert!(
            watcher_was_live,
            "Docker event watcher never reported an active stream"
        );
        assert!(
            observed,
            "Docker event did not trigger a second inventory snapshot: {:?}",
            status(&shared.lock().unwrap().module("docker.inventory")).unwrap()
        );
        assert!(
            shared.lock().unwrap().audit_count().unwrap() >= 1,
            "startup gap reconciliation should be audited"
        );
        drop(shared);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn malformed_and_duplicate_daemon_rows_fail_without_publishing_a_generation() {
        let (d, st) = store("invalid");
        let ns = st.module("docker.inventory");
        let socket = d.join("docker.sock");
        let bad_json = serve(socket.clone(), "not-json".into());
        assert!(reconcile_with_socket(&ns, &socket, true, "t1").is_err());
        bad_json.join().unwrap();
        let duplicate = serve(
            socket.clone(),
            json!([row("same", "one", "running"), row("same", "two", "exited")]).to_string(),
        );
        assert!(reconcile_with_socket(&ns, &socket, true, "t2").is_err());
        duplicate.join().unwrap();
        assert_eq!(status(&ns).unwrap()["available"], false);
        drop(st);
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn local_socket_inventory_whitelists_metadata_and_reconciles_gap() {
        let (d, st) = store("diff");
        let ns = st.module("docker.inventory");
        let socket = d.join("docker.sock");
        let h = serve(
            socket.clone(),
            json!([row("id1", "one", "running"), row("id2", "two", "exited")]).to_string(),
        );
        let first = reconcile_with_socket(&ns, &socket, false, "t1").unwrap();
        h.join().unwrap();
        assert_eq!(first["counts"]["observed"], 2);
        assert_eq!(first["status"], "complete");
        let h = serve(
            socket.clone(),
            json!([row("id1", "one", "exited"), row("id3", "three", "running")]).to_string(),
        );
        let second = reconcile_with_socket(&ns, &socket, true, "t2").unwrap();
        h.join().unwrap();
        assert_eq!(second["status"], "reconciled_after_gap");
        assert_eq!(second["counts"]["added"], 1);
        assert_eq!(second["counts"]["changed"], 1);
        assert_eq!(second["counts"]["removed"], 1);
        let saved = ns.get(KEY).unwrap().unwrap().to_string();
        assert!(!saved.contains("Command"));
        assert!(!saved.contains("Labels"));
        drop(st);
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn too_many_containers_leave_prior_generation_uncertain() {
        let (d, st) = store("cap");
        let ns = st.module("docker.inventory");
        let socket = d.join("docker.sock");
        let first = serve(
            socket.clone(),
            json!([row("stable", "stable", "running")]).to_string(),
        );
        let baseline = reconcile_with_socket(&ns, &socket, false, "t1").unwrap();
        first.join().unwrap();
        let rows = (0..=MAX_CONTAINERS)
            .map(|i| row(&format!("id{i}"), "n", "running"))
            .collect::<Vec<_>>();
        let over = serve(socket.clone(), json!(rows).to_string());
        let refused = reconcile_with_socket(&ns, &socket, true, "t2").unwrap();
        over.join().unwrap();
        assert_eq!(refused["status"], "incomplete");
        assert_eq!(refused["uncertain"], true);
        assert_eq!(refused["generation"], baseline["generation"]);
        drop(st);
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn missing_docker_socket_is_unavailable_not_empty() {
        let (d, st) = store("missing");
        let ns = st.module("docker.inventory");
        let result = reconcile(&ns, false, "t");
        assert!(result.is_err());
        assert_eq!(status(&ns).unwrap()["available"], false);
        drop(st);
        let _ = std::fs::remove_dir_all(d);
    }
}
