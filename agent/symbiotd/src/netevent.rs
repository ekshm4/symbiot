//! The network probe's userspace half — `03-agent/02-capture-core/ebpf-network`.
//!
//! The BPF programs that attach to the kernel are in `symbiotd-ebpf`; what is
//! here is everything that turns a raw probe record into an event, which is
//! where all the decisions actually live: how an address is written, what
//! counts as loopback, how UDP is folded into windows, and which fields the
//! event carries.
//!
//! Splitting it this way is not only tidiness — the kernel half needs root and
//! a VM to exercise, and every rule below can be got wrong without the kernel
//! being involved at all.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Behaviour 4's window.
pub const UDP_WINDOW_SECS: u64 = 10;
/// DNS is captured by the DNS probe, so UDP/53 is excluded here (behaviour 4).
pub const DNS_PORT: u16 = 53;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Outbound,
    Inbound,
    /// Behaviour 5: loopback, and only when asked for.
    Internal,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Outbound => "outbound",
            Direction::Inbound => "inbound",
            Direction::Internal => "internal",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Proto {
    Tcp,
    Udp,
}

impl Proto {
    pub fn as_str(self) -> &'static str {
        match self {
            Proto::Tcp => "tcp",
            Proto::Udp => "udp",
        }
    }
}

/// One record as the probe hands it up.
#[derive(Debug, Clone)]
pub struct Conn {
    pub pid: u32,
    pub comm: String,
    pub executable: Option<String>,
    pub saddr: IpAddr,
    pub sport: u16,
    pub daddr: IpAddr,
    pub dport: u16,
    pub proto: Proto,
    pub direction: Direction,
}

/// Behaviour 6: IPv6 in compressed canonical form, and an IPv4-mapped IPv6
/// address written as IPv4.
///
/// `Ipv6Addr`'s own Display already compresses, so the work here is the
/// mapping case: `::ffff:1.2.3.4` is an IPv4 address that happens to be
/// travelling in a v6 socket, and reporting it as v6 would make the same host
/// appear as two different destinations in the Globe and the cache.
pub fn canonical_ip(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => v4.to_string(),
            // `to_ipv4()` would also unwrap ::1 and ::, which are NOT IPv4
            // addresses; only the v4-MAPPED range is.
            None => v6.to_string(),
        },
    }
}

/// Behaviour 5's definition of loopback, for both families.
pub fn is_loopback(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => {
            v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v| v.is_loopback())
        }
    }
}

/// Behaviour 5: loopback traffic is emitted as `internal`, and ONLY when
/// `capture.network.include_loopback` is on (default off).
///
/// Returns the direction to use, or None when the event must not be emitted.
/// Dropping it entirely rather than emitting a filtered marker is deliberate:
/// on a developer machine loopback is most of the traffic, and a stream full
/// of suppressed markers is as unusable as the traffic itself.
pub fn loopback_gate(c: &Conn, include_loopback: bool) -> Option<Direction> {
    let lo = is_loopback(c.daddr) || is_loopback(c.saddr);
    if !lo {
        return Some(c.direction);
    }
    if include_loopback {
        Some(Direction::Internal)
    } else {
        None
    }
}

/// Behaviours 1 and 2: the `network/connection` event.
pub fn connection_event(c: &Conn, dir: Direction, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "network", "type": "connection",
                  "action": "start", "outcome": "success",
                  "module": "capture.network"},
        "process": {"pid": c.pid, "name": c.comm, "executable": c.executable},
        "source": {"ip": canonical_ip(c.saddr), "port": c.sport},
        "destination": {"ip": canonical_ip(c.daddr), "port": c.dport},
        "network": {"transport": c.proto.as_str(), "direction": dir.as_str(),
                    "community_id": community_id(c)},
    })
}

/// Behaviour 7: a new listening socket.
pub fn listen_event(pid: u32, comm: &str, exe: Option<&str>, addr: IpAddr, port: u16, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "network", "type": "start",
                  "action": "listen", "outcome": "success",
                  "module": "capture.network"},
        "process": {"pid": pid, "name": comm, "executable": exe},
        "source": {"ip": canonical_ip(addr), "port": port},
        "network": {"direction": "inbound"},
    })
}

/// Behaviour 3: on close, the totals.
pub fn end_event(c: &Conn, bytes_out: u64, bytes_in: u64, duration_ms: u64, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "network", "type": "end",
                  "action": "close", "outcome": "success",
                  "module": "capture.network", "duration": duration_ms * 1_000_000},
        "process": {"pid": c.pid, "name": c.comm, "executable": c.executable},
        "source": {"ip": canonical_ip(c.saddr), "port": c.sport,
                   "bytes": bytes_out},
        "destination": {"ip": canonical_ip(c.daddr), "port": c.dport,
                        "bytes": bytes_in},
        "network": {"transport": c.proto.as_str(),
                    "bytes": bytes_out + bytes_in,
                    "community_id": community_id(c)},
    })
}

/// A stable id for one flow, so a query and its response, or a start and its
/// end, can be joined.
///
/// ponytail: the 5-tuple joined with the lower endpoint first, not the real
/// Community ID v1 (which is a seeded SHA-1 in base64). The property every
/// consumer needs is that both directions of one flow produce the SAME id;
/// swap in the real algorithm when something outside Symbiot has to read it.
pub fn community_id(c: &Conn) -> String {
    let (a, ap, b, bp) = {
        let s = (canonical_ip(c.saddr), c.sport);
        let d = (canonical_ip(c.daddr), c.dport);
        if (s.0.as_str(), s.1) <= (d.0.as_str(), d.1) {
            (s.0, s.1, d.0, d.1)
        } else {
            (d.0, d.1, s.0, s.1)
        }
    };
    format!("1:{}:{a}:{ap}:{b}:{bp}", c.proto.as_str())
}

/// Behaviour 4's key: one bucket per (pid, 5-tuple).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct UdpKey {
    pid: u32,
    saddr: String,
    sport: u16,
    daddr: String,
    dport: u16,
}

#[derive(Debug, Clone)]
struct UdpBucket {
    conn: Conn,
    packets: u64,
    bytes_out: u64,
    bytes_in: u64,
    window_start: u64,
}

/// Behaviour 4: fold UDP into one event per (pid, 5-tuple) per 10 s window,
/// excluding port 53.
pub struct UdpAggregator {
    buckets: HashMap<UdpKey, UdpBucket>,
    window: u64,
    /// Packets dropped because they were DNS, for `system.status`.
    excluded_dns: u64,
}

impl Default for UdpAggregator {
    fn default() -> Self {
        Self::new(UDP_WINDOW_SECS)
    }
}

impl UdpAggregator {
    pub fn new(window_secs: u64) -> Self {
        Self { buckets: HashMap::new(), window: window_secs.max(1), excluded_dns: 0 }
    }

    pub fn excluded_dns(&self) -> u64 {
        self.excluded_dns
    }

    pub fn open_windows(&self) -> usize {
        self.buckets.len()
    }

    /// Add a packet. Returns the event for a window that has just CLOSED, if
    /// this packet started a new one.
    pub fn observe(
        &mut self,
        c: &Conn,
        bytes_out: u64,
        bytes_in: u64,
        now_secs: u64,
        now_rfc3339: &str,
    ) -> Option<Value> {
        // Behaviour 4: DNS is the DNS probe's business. Counting it here too
        // would double every lookup in the per-process rollup.
        if c.dport == DNS_PORT || c.sport == DNS_PORT {
            self.excluded_dns += 1;
            return None;
        }
        let key = UdpKey {
            pid: c.pid,
            saddr: canonical_ip(c.saddr),
            sport: c.sport,
            daddr: canonical_ip(c.daddr),
            dport: c.dport,
        };
        match self.buckets.get_mut(&key) {
            Some(b) if now_secs.saturating_sub(b.window_start) < self.window => {
                b.packets += 1;
                b.bytes_out += bytes_out;
                b.bytes_in += bytes_in;
                None
            }
            Some(b) => {
                // The window has elapsed: emit what it held and start again.
                let done = Self::event(b, now_rfc3339);
                b.packets = 1;
                b.bytes_out = bytes_out;
                b.bytes_in = bytes_in;
                b.window_start = now_secs;
                Some(done)
            }
            None => {
                self.buckets.insert(
                    key,
                    UdpBucket {
                        conn: c.clone(),
                        packets: 1,
                        bytes_out,
                        bytes_in,
                        window_start: now_secs,
                    },
                );
                None
            }
        }
    }

    /// Close every window older than the limit — called on a timer, and at
    /// shutdown, so a quiet flow's last window is not lost.
    pub fn flush_expired(&mut self, now_secs: u64, now_rfc3339: &str) -> Vec<Value> {
        let expired: Vec<UdpKey> = self
            .buckets
            .iter()
            .filter(|(_, b)| now_secs.saturating_sub(b.window_start) >= self.window)
            .map(|(k, _)| k.clone())
            .collect();
        let mut out = Vec::new();
        for k in expired {
            if let Some(b) = self.buckets.remove(&k) {
                out.push(Self::event(&b, now_rfc3339));
            }
        }
        // Deterministic order, so two runs over the same input agree.
        out.sort_by(|a, b| {
            a["destination"]["port"].as_u64().cmp(&b["destination"]["port"].as_u64())
        });
        out
    }

    pub fn flush_all(&mut self, now_rfc3339: &str) -> Vec<Value> {
        let mut out: Vec<Value> =
            self.buckets.drain().map(|(_, b)| Self::event(&b, now_rfc3339)).collect();
        out.sort_by(|a, b| {
            a["destination"]["port"].as_u64().cmp(&b["destination"]["port"].as_u64())
        });
        out
    }

    fn event(b: &UdpBucket, now: &str) -> Value {
        let mut e = connection_event(&b.conn, b.conn.direction, now);
        e["network"]["packets"] = json!(b.packets);
        e["source"]["bytes"] = json!(b.bytes_out);
        e["destination"]["bytes"] = json!(b.bytes_in);
        e["network"]["bytes"] = json!(b.bytes_out + b.bytes_in);
        // The window is stated on the event, so a reader knows this is an
        // aggregate and not a single packet.
        e["network"]["window_secs"] = json!(UDP_WINDOW_SECS);
        e
    }
}

/// Parse an address the way the probe reports it: 16 bytes plus a family, so
/// a v4 address arrives zero-padded.
pub fn addr_from_probe(family: u16, bytes: &[u8; 16]) -> IpAddr {
    match family {
        // AF_INET
        2 => IpAddr::V4(Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3])),
        // AF_INET6
        10 => IpAddr::V6(Ipv6Addr::from(*bytes)),
        // Anything else is a probe bug, not user input. Reporting it as
        // 0.0.0.0 would silently attribute traffic to a real address.
        _ => IpAddr::V4(Ipv4Addr::UNSPECIFIED),
    }
}
