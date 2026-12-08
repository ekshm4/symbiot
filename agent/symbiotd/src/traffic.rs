//! Opt-in loopback HTTP forward proxy. CONNECT passes TLS through untouched.
//! Request bodies are relayed, never stored. Headers are redacted before persistence.
use crate::workspace::{clean, Shared};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
pub struct Proxy {
    pub address: String,
    pub stop: Arc<AtomicBool>,
}
impl Drop for Proxy {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
pub fn start(shared: &Shared) -> Result<Value, String> {
    let mut w = shared.lock().map_err(|e| e.to_string())?;
    if let Some(p) = &w.proxy {
        return Ok(json!({"applied":true,"address":p.address,"already_running":true}));
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let address = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .to_string();
    let stop = Arc::new(AtomicBool::new(false));
    w.proxy = Some(Proxy {
        address: address.clone(),
        stop: stop.clone(),
    });
    drop(w);
    let shared = shared.clone();
    let count = Arc::new(AtomicUsize::new(0));
    let own = address.clone();
    std::thread::spawn(move || {
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut client, _)) => {
                    if count.load(Ordering::Relaxed) >= 16 {
                        let _ = client.write_all(
                            b"HTTP/1.1 503 Busy\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                        );
                        continue;
                    }
                    count.fetch_add(1, Ordering::Relaxed);
                    let (shared, count, own) = (shared.clone(), count.clone(), own.clone());
                    std::thread::spawn(move || {
                        let _ = client.set_read_timeout(Some(Duration::from_secs(20)));
                        let _ = client.set_write_timeout(Some(Duration::from_secs(20)));
                        if let Err(e) = forward(&mut client, &shared, &own) {
                            let _=client.write_all(b"HTTP/1.1 502 Bad Gateway\r\nConnection: close\r\nContent-Length: 0\r\n\r\n");
                            record(
                                &shared,
                                json!({"method":"error","host":"","path":"","status":502,"error":e}),
                            );
                        }
                        count.fetch_sub(1, Ordering::Relaxed);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                Err(_) => break,
            }
        }
    });
    Ok(
        json!({"applied":true,"address":address,"scope":"Configure an application to use this explicit proxy. HTTPS is not decrypted."}),
    )
}
fn record(shared: &Shared, mut row: Value) {
    row["id"] = json!(format!(
        "http-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    row["time"] = json!(crate::normalize::now_rfc3339());
    if let Ok(mut w) = shared.lock() {
        let mut d = w.data.clone();
        let a = d["requests"].as_array_mut().unwrap();
        a.insert(0, clean(&row));
        a.truncate(500);
        if let Err(e) = w.commit(d) {
            eprintln!("symbiotd: proxy record could not be saved: {e}");
        }
    }
}
pub fn apply(
    headers: &[(String, String)],
    policies: &Value,
) -> (Vec<(String, String)>, Vec<Value>) {
    let mut out = Vec::new();
    let mut changes = Vec::new();
    for (k, v) in headers {
        let mut next = Some(v.clone());
        for p in policies
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| p["enabled"] == true)
        {
            if p["headers"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|s| s.as_str().is_some_and(|s| s.eq_ignore_ascii_case(k)))
            {
                next = p["replacement"].as_str().map(str::to_owned);
                changes.push(json!({"policy":p["id"],"header":k,"before":crate::redact::redact_header("http",k,v).0,"after":next}));
            }
        }
        if let Some(v) = next {
            out.push((k.clone(), v));
        }
    }
    (out, changes)
}
fn forward(client: &mut TcpStream, shared: &Shared, own: &str) -> Result<(), String> {
    let started = Instant::now();
    let mut reader = BufReader::new(client.try_clone().map_err(|e| e.to_string())?);
    let mut header = Vec::new();
    loop {
        let mut line = Vec::new();
        reader
            .by_ref()
            .take(16385)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if line.is_empty() || header.len() + line.len() > 16384 {
            return Err("Request headers exceed 16 KiB".into());
        }
        let end = line == b"\r\n";
        header.extend(line);
        if end {
            break;
        }
    }
    let text = String::from_utf8(header).map_err(|_| "Headers must be UTF-8")?;
    let mut lines = text.split("\r\n");
    let first = lines.next().ok_or("Missing request line")?;
    let parts: Vec<_> = first.split_whitespace().collect();
    if parts.len() != 3 || !["HTTP/1.0", "HTTP/1.1"].contains(&parts[2]) {
        return Err("Expected an HTTP/1 request".into());
    }
    let method = parts[0];
    if !method.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err("Invalid method".into());
    }
    let target = parts[1];
    let mut headers = Vec::new();
    let mut length = None;
    for line in lines.filter(|s| !s.is_empty()) {
        let (k, v) = line.split_once(':').ok_or("Malformed header")?;
        if k.is_empty() || !k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
            return Err("Invalid header name".into());
        }
        if k.eq_ignore_ascii_case("transfer-encoding") {
            return Err("Chunked request bodies are not supported".into());
        }
        if k.eq_ignore_ascii_case("content-length") {
            if length.is_some() {
                return Err("Duplicate Content-Length".into());
            }
            length = Some(
                v.trim()
                    .parse::<usize>()
                    .map_err(|_| "Invalid Content-Length")?,
            );
        }
        headers.push((k.to_owned(), v.trim().to_owned()));
    }
    let size = length.unwrap_or(0);
    if size > 1024 * 1024 {
        return Err("Request body exceeds 1 MiB".into());
    }
    let connect = method == "CONNECT";
    let (authority, path) = if connect {
        (target.to_owned(), String::new())
    } else {
        let rest = target
            .strip_prefix("http://")
            .ok_or("Use an absolute http:// proxy URL")?;
        let end = rest.find('/').unwrap_or(rest.len());
        (
            rest[..end].to_owned(),
            if end == rest.len() {
                "/".into()
            } else {
                rest[end..].into()
            },
        )
    };
    if authority.contains('@') || authority.contains('#') || authority.is_empty() {
        return Err("Invalid authority".into());
    }
    let endpoint = if connect
        || authority
            .rsplit_once(':')
            .is_some_and(|(_, s)| s.parse::<u16>().is_ok())
    {
        authority.clone()
    } else {
        format!("{authority}:80")
    };
    let addresses: Vec<_> = endpoint
        .to_socket_addrs()
        .map_err(|_| "Could not resolve proxy target")?
        .collect();
    if addresses.iter().any(|a| a.to_string() == own) {
        return Err("Proxy cannot connect to itself".into());
    }
    let mut upstream = addresses
        .iter()
        .find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(5)).ok())
        .ok_or("Could not connect to proxy target")?;
    let _ = upstream.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = upstream.set_write_timeout(Some(Duration::from_secs(20)));
    if connect {
        record(
            shared,
            json!({"method":method,"host":authority,"path":"TLS passthrough","status":200,"tls":true,"headers":[],"changes":[],"duration_ms":started.elapsed().as_millis()}),
        );
        client
            .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
            .map_err(|e| e.to_string())?;
        let mut up = upstream.try_clone().map_err(|e| e.to_string())?;
        let mut down = client.try_clone().map_err(|e| e.to_string())?;
        let reader = std::thread::spawn(move || {
            let _ = std::io::copy(&mut reader.take(256 * 1024 * 1024), &mut up);
            let _ = up.shutdown(std::net::Shutdown::Write);
        });
        let _ = std::io::copy(&mut upstream.take(256 * 1024 * 1024), &mut down);
        let _ = down.shutdown(std::net::Shutdown::Both);
        let _ = reader.join();
        return Ok(());
    }
    let policies = shared.lock().map_err(|e| e.to_string())?.data["policies"].clone();
    let (out, changes) = apply(&headers, &policies);
    write!(
        upstream,
        "{method} {path} HTTP/1.1\r\nHost: {authority}\r\nConnection: close\r\n"
    )
    .map_err(|e| e.to_string())?;
    for (k, v) in &out {
        if [
            "host",
            "connection",
            "proxy-connection",
            "proxy-authorization",
            "keep-alive",
            "upgrade",
            "expect",
        ]
        .iter()
        .any(|s| s.eq_ignore_ascii_case(k))
        {
            continue;
        }
        write!(upstream, "{k}: {v}\r\n").map_err(|e| e.to_string())?;
    }
    upstream.write_all(b"\r\n").map_err(|e| e.to_string())?;
    if size > 0 {
        if headers.iter().any(|(k, v)| {
            k.eq_ignore_ascii_case("expect") && v.eq_ignore_ascii_case("100-continue")
        }) {
            client
                .write_all(b"HTTP/1.1 100 Continue\r\n\r\n")
                .map_err(|e| e.to_string())?;
        }
        let copied = std::io::copy(&mut reader.take(size as u64), &mut upstream)
            .map_err(|e| e.to_string())?;
        if copied != size as u64 {
            return Err("Incomplete request body".into());
        }
    }
    let mut response = BufReader::new(upstream);
    let mut line = String::new();
    response
        .by_ref()
        .take(8192)
        .read_line(&mut line)
        .map_err(|e| e.to_string())?;
    let status = line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or("Invalid upstream response")?;
    client
        .write_all(line.as_bytes())
        .map_err(|e| e.to_string())?;
    let bytes =
        std::io::copy(&mut response.take(256 * 1024 * 1024), client).map_err(|e| e.to_string())?;
    let redacted: Vec<_> = headers
        .iter()
        .map(|(k, v)| json!({"name":k,"value":crate::redact::redact_header("http",k,v).0}))
        .collect();
    record(
        shared,
        json!({"method":method,"host":authority,"path":path.split('?').next().unwrap_or("/"),"status":status,"tls":false,"headers":redacted,"changes":changes,"bytes":bytes,"duration_ms":started.elapsed().as_millis()}),
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn policy_strips_before_forwarding() {
        let d = crate::workspace::defaults();
        let (out, changes) = apply(
            &[
                ("Referer".into(), "https://private.example".into()),
                ("User-Agent".into(), "Browser".into()),
                ("Authorization".into(), "Bearer secret".into()),
            ],
            &d["policies"],
        );
        assert!(!out.iter().any(|(k, _)| k == "Referer"));
        assert!(out
            .iter()
            .any(|(k, v)| k == "User-Agent" && v == "Symbiot/1"));
        assert_eq!(changes.len(), 2);
    }
}
