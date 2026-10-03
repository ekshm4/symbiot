//! S5 mock agent — the Agent side of `app-agent-protocol.md`, just enough of
//! it to feed the App a live stream at a controlled rate.
//!
//! Throwaway spike code. Implements, from the contract:
//!   §1 framing   — JSON-RPC 2.0, UTF-8, newline-delimited, one object per line
//!   §2 transport — Unix socket (path is an argument; the real one is
//!                  /run/symbiot/symbiotd.sock, which needs root to create)
//!   §4 handshake — no method is accepted before `system.hello`
//!   §5 errors    — JSON-RPC error objects with the documented data.code values
//!
//! Methods served: system.hello, system.ping, events.subscribe,
//! destinations.list, geo.status. Enough for `globe` and `event-stream-view`.
//!
//! Deliberately NOT here: TLS/remote transport (§3), SO_PEERCRED identity
//! checks (§2 — the socket is created mode 0600 under the running user
//! instead), reconnect/replay (§6), and every tool the two views do not call.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// ------------------------------------------------------------------ generator
// Same xorshift + event shape as the S6 spike, so the two produce comparable
// events. The envelope is event-schema.md §1.

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn range(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[(self.next() % v.len() as u64) as usize]
    }
}

const PROGS: &[&str] = &[
    "chrome", "curl", "apt-get", "git", "NetworkManager", "node",
    "systemd-resolved", "dockerd", "code", "firefox",
];

/// The `globe_session` fixture's endpoints (`00-foundation/mocks/fixtures.md`),
/// plus enough filler to reach the 500 the section budget names. Paris is home.
/// lat/lon are approximate; the spike measures rendering, not cartography.
const CITIES: &[(&str, &str, f64, f64)] = &[
    ("Frankfurt", "DE", 50.11, 8.68),
    ("Ashburn", "US", 39.04, -77.49),
    ("Sofia", "BG", 42.70, 23.32),
    ("Amsterdam", "NL", 52.37, 4.90),
    ("Singapore", "SG", 1.35, 103.82),
    ("Sao Paulo", "BR", -23.55, -46.63),
    ("Dublin", "IE", 53.35, -6.26),
    ("Tokyo", "JP", 35.68, 139.69),
    ("Sydney", "AU", -33.87, 151.21),
    ("Nairobi", "KE", -1.29, 36.82),
    ("Mumbai", "IN", 19.08, 72.88),
    ("Toronto", "CA", 43.65, -79.38),
];
const HOME: (&str, f64, f64) = ("Paris", 48.86, 2.35);

/// `destinations_mix`: 280 ok, 15 watch, 5 flagged, with 91.207.4.18 flagged.
fn verdict_for(i: u64) -> &'static str {
    match i % 60 {
        7 => "flagged",
        3 | 23 | 43 => "watch",
        _ => "ok",
    }
}

/// One destination, derived from its index alone.
///
/// Both `destinations.list` and every event go through this, so an event's
/// `symbiot.destination_index` always names a destination the App was given.
/// Getting this wrong is invisible in the protocol and fatal to the
/// measurement: the globe matches arcs by that index, so mismatched sides draw
/// no arcs and the spike would report a flattering frame rate for an empty
/// screen.
struct Dest {
    ip: String,
    verdict: &'static str,
    city: &'static str,
    cc: &'static str,
    lat: f64,
    lon: f64,
    seen_today: bool,
}

fn dest(i: u64) -> Dest {
    let mut rng = Rng(0xD357_0000 ^ i.wrapping_mul(2_654_435_761).wrapping_add(1));
    let (city, cc, lat, lon) = CITIES[(i as usize) % CITIES.len()];
    let verdict = verdict_for(i);
    // The `sysupd_exfil` address, so the flagged case is the fixture's.
    let ip = if verdict == "flagged" {
        "91.207.4.18".to_string()
    } else {
        format!(
            "{}.{}.{}.{}",
            1 + rng.range(223),
            rng.range(256),
            rng.range(256),
            1 + rng.range(254)
        )
    };
    // Spread the filler endpoints around each real city so 500 dots do not sit
    // on twelve pixels.
    let jlat = (lat + (rng.range(2000) as f64 / 100.0 - 10.0)).clamp(-85.0, 85.0);
    let jlon = (lon + (rng.range(4000) as f64 / 100.0 - 20.0)).clamp(-180.0, 180.0);
    Dest { ip, verdict, city, cc, lat: jlat, lon: jlon, seen_today: i % 3 != 0 }
}

fn now_rfc3339() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let secs = d.as_secs();
    let rem = secs % 86_400;
    // Fixed date, real sub-second part: the App only parses and sorts these.
    format!(
        "2026-10-03T{:02}:{:02}:{:02}.{:06}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60,
        d.subsec_micros()
    )
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// One `network/connection` event, with the fields `globe` and
/// `event-stream-view` actually read. Kept on one line: the framing in §1
/// forbids embedded newlines.
fn network_event(rng: &mut Rng, seq: u64, endpoints: u64) -> String {
    // The index is drawn from the same range the App was given, so every event
    // names a destination it already knows about.
    let d_index = rng.range(endpoints);
    let d = dest(d_index);
    let prog = *rng.pick(PROGS);
    let ts = now_rfc3339();
    format!(
        r#"{{"jsonrpc":"2.0","method":"events.event","params":{{"schema":{{"version":"1.0"}},"@timestamp":"{ts}","event":{{"id":"{seq:026}","ingested":"{ts}","kind":"event","category":"network","type":"connection","action":"connect","outcome":"success","module":"capture.network","sequence":{seq}}},"agent":{{"id":"s5-mock","version":"0.0.0-spike"}},"host":{{"hostname":"s5-mock"}},"symbiot":{{"redactions":[],"verdict":"{verdict}","destination_index":{d_index}}},"process":{{"name":"{prog}","pid":{pid}}},"network":{{"transport":"tcp","direction":"outbound","bytes":{bytes}}},"destination":{{"ip":"{ip}","port":{port},"geo":{{"country_iso_code":"{cc}","city_name":"{city}","location":{{"lat":{lat:.2},"lon":{lon:.2}}}}}}}}}}}"#,
        verdict = d.verdict,
        ip = d.ip,
        cc = d.cc,
        city = esc(d.city),
        lat = d.lat,
        lon = d.lon,
        pid = 1000 + rng.range(60_000),
        bytes = rng.range(2_000_000),
        port = rng.pick(&[443u64, 80, 22, 53, 4242, 8080]),
    )
}

// -------------------------------------------------------------------- methods

fn hello_result(id: &str) -> String {
    // Contract §4. role=owner because a local user in group symbiot is owner (§2).
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"result":{{"protocol":"1.0","agent":{{"id":"s5-mock-0000","hostname":"s5-mock","version":"0.0.0-spike"}},"role":"owner","features":["subscriptions"],"remote_operator_enabled":false}}}}"#
    )
}

fn geo_status_result(id: &str) -> String {
    // `globe` behavior 1 reads home from enrichment.home_city; behavior 8 is the
    // no-database case, which `--no-geo` exercises.
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"result":{{"database_present":true,"home_city":{{"name":"{}","lat":{},"lon":{}}},"note":"geoip is computed locally, no lookup leaves the machine"}}}}"#,
        HOME.0, HOME.1, HOME.2
    )
}

/// `destinations.list`, which `globe` behavior 3 colours arcs from. `count` is
/// how many endpoints to return — the section budget's number is 500.
fn destinations_result(id: &str, count: u64) -> String {
    let mut items = String::new();
    for i in 0..count {
        if i > 0 {
            items.push(',');
        }
        let d = dest(i);
        items.push_str(&format!(
            r#"{{"index":{i},"ip":"{}","verdict":"{}","seen_today":{},"geo":{{"country_iso_code":"{}","city_name":"{}","location":{{"lat":{:.2},"lon":{:.2}}}}},"programs":["{}"]}}"#,
            d.ip,
            d.verdict,
            d.seen_today,
            d.cc,
            esc(d.city),
            d.lat,
            d.lon,
            esc(PROGS[(i as usize) % PROGS.len()]),
        ));
    }
    format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"destinations":[{items}]}}}}"#)
}

fn err(id: &str, code: i64, msg: &str, data_code: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"error":{{"code":{code},"message":"{}","data":{{"code":"{data_code}"}}}}}}"#,
        esc(msg)
    )
}

// ----------------------------------------------------------------- tiny parser
// One flat JSON object per line, string/number values only. Enough to pull
// "method", "id" and a couple of params without a JSON crate.

fn field(line: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = line.find(&pat)? + pat.len();
    let rest = line[i..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    if let Some(r) = rest.strip_prefix('"') {
        let end = r.find('"')?;
        Some(r[..end].to_string())
    } else {
        let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-' || c == '.')).unwrap_or(rest.len());
        if end == 0 {
            None
        } else {
            Some(rest[..end].to_string())
        }
    }
}

// --------------------------------------------------------------------- session

#[derive(Clone, Copy)]
struct Cfg {
    rate: u64,
    endpoints: u64,
    dur: u64,
    no_geo: bool,
}

fn serve(stream: UnixStream, cfg: &Cfg) {
    let mut out = match stream.try_clone() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("clone failed: {e}");
            return;
        }
    };
    let reader = BufReader::new(stream);
    let mut hello_done = false;
    let mut subscribed = false;
    let mut rng = Rng(0x5EED_5555);
    let mut seq = 0u64;

    // The reader drives: a request is answered, and once subscribed the
    // connection streams events at `rate` until `dur` elapses. One thread per
    // connection, which is all a spike needs.
    for line in reader.lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let method = field(&line, "method").unwrap_or_default();
        let id = field(&line, "id").unwrap_or_else(|| "null".into());
        let id = if line.contains(&format!("\"id\":\"{id}\"")) {
            format!("\"{id}\"")
        } else {
            id
        };

        // §4: no other method is accepted before system.hello.
        if !hello_done && method != "system.hello" {
            let _ = writeln!(out, "{}", err(&id, -32002, "handshake required", "NOT_AUTHENTICATED"));
            continue;
        }

        let reply = match method.as_str() {
            "system.hello" => {
                hello_done = true;
                hello_result(&id)
            }
            "system.ping" => format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"pong":true}}}}"#),
            "geo.status" => {
                if cfg.no_geo {
                    format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"database_present":false}}}}"#)
                } else {
                    geo_status_result(&id)
                }
            }
            "destinations.list" => destinations_result(&id, cfg.endpoints),
            "events.subscribe" => {
                subscribed = true;
                format!(r#"{{"jsonrpc":"2.0","id":{id},"result":{{"subscription":"sub-1"}}}}"#)
            }
            other => err(&id, -32601, &format!("method not found: {other}"), "NOT_FOUND"),
        };
        if writeln!(out, "{reply}").is_err() {
            return;
        }

        if !subscribed {
            continue;
        }

        // Stream. Paced per millisecond, like the S2 and S6 generators, so the
        // rate is honest rather than a burst. Writes are line-buffered by hand
        // into one syscall per millisecond-batch to keep the agent side cheap —
        // the point of the spike is the App, not this.
        let start = Instant::now();
        let per_ms = cfg.rate as f64 / 1000.0;
        let mut credit = 0.0f64;
        let mut next = Instant::now();
        let mut buf = String::with_capacity(64 * 1024);
        while start.elapsed() < Duration::from_secs(cfg.dur) {
            next += Duration::from_millis(1);
            credit += per_ms;
            buf.clear();
            while credit >= 1.0 {
                seq += 1;
                buf.push_str(&network_event(&mut rng, seq, cfg.endpoints));
                buf.push('\n');
                credit -= 1.0;
            }
            if !buf.is_empty() && out.write_all(buf.as_bytes()).is_err() {
                return;
            }
            let now = Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else {
                next = now;
            }
        }
        let _ = writeln!(
            out,
            r#"{{"jsonrpc":"2.0","method":"events.done","params":{{"sent":{seq}}}}}"#
        );
        eprintln!("stream finished: {seq} events at a {} /s target", cfg.rate);
        return;
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: &str| -> String {
        a.iter()
            .position(|x| x == &format!("--{k}"))
            .and_then(|i| a.get(i + 1))
            .cloned()
            .unwrap_or_else(|| d.to_string())
    };
    let path = get("socket", "/tmp/s5-agent.sock");
    let cfg = Cfg {
        rate: get("rate", "1000").parse().expect("rate"),
        endpoints: get("endpoints", "500").parse().expect("endpoints"),
        dur: get("dur", "60").parse().expect("dur"),
        no_geo: a.iter().any(|x| x == "--no-geo"),
    };

    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).expect("bind");
    // The real socket is 0660 root:symbiot (contract §2). This one runs as the
    // user, so 0600 is the honest equivalent: nobody else gets in either.
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    eprintln!(
        "s5-mock-agent on {path} — rate {}/s, {} endpoints, {} s per subscription",
        cfg.rate, cfg.endpoints, cfg.dur
    );

    for s in listener.incoming() {
        match s {
            Ok(s) => {
                let c = cfg;
                std::thread::spawn(move || serve(s, &c));
            }
            Err(e) => eprintln!("accept failed: {e}"),
        }
    }
}
