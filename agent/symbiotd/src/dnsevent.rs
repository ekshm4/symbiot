//! The DNS probe's userspace half — `03-agent/02-capture-core/ebpf-dns`.
//!
//! The wire parser is the only place in Symbiot that reads attacker-controlled
//! bytes in a loop, so it is written to be boring: no recursion, every read
//! bounds-checked, a hard cap on labels, and a compression-pointer rule that
//! can only ever move backwards. Behaviour 4 says a malformed packet must be
//! dropped with a counter and never crash the parser — that is a property of
//! this file, not of the fuzzer that checks it.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Behaviour 5: the BPF program reads at most this much payload per packet.
/// Exported so the parser and the BPF side cannot disagree about it.
pub const PAYLOAD_CAP: usize = 512;

/// Behaviour 2's pairing window.
pub const PAIR_WINDOW_SECS: u64 = 5;

/// The systemd-resolved stub. Behaviour 3: a query to it is attributed to the
/// process that asked, not to resolved.
pub const STUB_RESOLVERS: [&str; 2] = ["127.0.0.53", "127.0.0.54"];

/// A DNS header is 12 bytes; a question needs at least a root label plus
/// qtype and qclass.
const HEADER_LEN: usize = 12;
/// A name cannot be longer than this on the wire, so a parser that has walked
/// further is following a loop.
const MAX_NAME_LEN: usize = 255;
const MAX_LABELS: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsError {
    /// Shorter than a header, or a field runs off the end.
    Truncated,
    /// A compression pointer that does not move backwards, or too many labels.
    BadPointer,
    /// A label length byte in the reserved range.
    BadLabel,
    /// No question section at all.
    NoQuestion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    pub qtype: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Packet {
    pub id: u16,
    pub is_response: bool,
    pub rcode: u8,
    pub question: Question,
    /// A and AAAA answers only; the rest is not what the Globe needs.
    pub resolved: Vec<IpAddr>,
    /// True when the payload was cut at PAYLOAD_CAP, so a consumer knows the
    /// answer list may be incomplete rather than empty.
    pub truncated_capture: bool,
}

/// The qtype names the event carries. Numbers a user would have to look up
/// are not a plain-language layer.
pub fn qtype_name(t: u16) -> &'static str {
    match t {
        1 => "A",
        2 => "NS",
        5 => "CNAME",
        6 => "SOA",
        12 => "PTR",
        15 => "MX",
        16 => "TXT",
        28 => "AAAA",
        33 => "SRV",
        64 => "SVCB",
        65 => "HTTPS",
        255 => "ANY",
        _ => "UNKNOWN",
    }
}

pub fn rcode_name(c: u8) -> &'static str {
    match c {
        0 => "NOERROR",
        1 => "FORMERR",
        2 => "SERVFAIL",
        3 => "NXDOMAIN",
        4 => "NOTIMP",
        5 => "REFUSED",
        _ => "UNKNOWN",
    }
}

/// Read a name at `pos`. Iterative, bounds-checked, and a pointer may only
/// jump BACKWARDS — which is what makes a compression loop impossible rather
/// than merely unlikely.
fn read_name(buf: &[u8], mut pos: usize) -> Result<(String, usize), DnsError> {
    let mut out = String::new();
    let mut jumped = false;
    let mut after = pos;
    let mut labels = 0usize;
    let mut lowest_pointer = usize::MAX;

    loop {
        if labels > MAX_LABELS || out.len() > MAX_NAME_LEN {
            return Err(DnsError::BadPointer);
        }
        let len = *buf.get(pos).ok_or(DnsError::Truncated)?;
        match len & 0xC0 {
            0x00 => {
                if len == 0 {
                    if !jumped {
                        after = pos + 1;
                    }
                    // The root label on its own is the root name, which is a
                    // valid name but not a question anyone asked.
                    return Ok((out, after));
                }
                let start = pos + 1;
                let end = start + len as usize;
                let label = buf.get(start..end).ok_or(DnsError::Truncated)?;
                if !out.is_empty() {
                    out.push('.');
                }
                // Non-ASCII and control bytes are written escaped rather than
                // passed through: this string ends up in the UI and in a
                // model prompt, and a raw control byte in either is a problem
                // of its own.
                for b in label {
                    match b {
                        0x20..=0x7e if *b != b'\\' => out.push(*b as char),
                        _ => out.push_str(&format!("\\{b:03}")),
                    }
                }
                pos = end;
                labels += 1;
            }
            0xC0 => {
                let b2 = *buf.get(pos + 1).ok_or(DnsError::Truncated)? as usize;
                let target = (((len & 0x3F) as usize) << 8) | b2;
                if !jumped {
                    after = pos + 2;
                    jumped = true;
                }
                // Strictly backwards, and strictly decreasing across jumps.
                if target >= pos || target >= lowest_pointer || target < HEADER_LEN {
                    return Err(DnsError::BadPointer);
                }
                lowest_pointer = target;
                pos = target;
                labels += 1;
            }
            // 0x40 and 0x80 are reserved; a packet using them is malformed.
            _ => return Err(DnsError::BadLabel),
        }
    }
}

fn be16(buf: &[u8], pos: usize) -> Result<u16, DnsError> {
    let hi = *buf.get(pos).ok_or(DnsError::Truncated)? as u16;
    let lo = *buf.get(pos + 1).ok_or(DnsError::Truncated)? as u16;
    Ok((hi << 8) | lo)
}

/// Parse one DNS payload. Never panics for any input — behaviour 4.
pub fn parse(payload: &[u8]) -> Result<Packet, DnsError> {
    // Behaviour 5: the BPF side caps the read, and so does this, so a parser
    // fed a larger buffer by a future caller still reads no further.
    let truncated_capture = payload.len() >= PAYLOAD_CAP;
    let buf = &payload[..payload.len().min(PAYLOAD_CAP)];

    if buf.len() < HEADER_LEN {
        return Err(DnsError::Truncated);
    }
    let id = be16(buf, 0)?;
    let flags = be16(buf, 2)?;
    let is_response = flags & 0x8000 != 0;
    let rcode = (flags & 0x000F) as u8;
    let qdcount = be16(buf, 4)?;
    let ancount = be16(buf, 6)?;
    if qdcount == 0 {
        return Err(DnsError::NoQuestion);
    }

    let (name, mut pos) = read_name(buf, HEADER_LEN)?;
    if name.is_empty() {
        return Err(DnsError::NoQuestion);
    }
    let qtype = be16(buf, pos)?;
    pos += 4; // qtype + qclass

    // Skip any further questions, so the answer walk starts in the right
    // place on a multi-question packet.
    for _ in 1..qdcount {
        let (_, next) = read_name(buf, pos)?;
        pos = next + 4;
    }

    let mut resolved = Vec::new();
    for _ in 0..ancount {
        // A truncated answer section is not a malformed packet when the
        // capture itself was capped — it is the expected result of behaviour
        // 5, and dropping the whole event would lose the question too.
        let Ok((_, next)) = read_name(buf, pos) else { break };
        pos = next;
        let Ok(rtype) = be16(buf, pos) else { break };
        let Ok(rdlen) = be16(buf, pos + 8) else { break };
        let rdata_at = pos + 10;
        let rdlen = rdlen as usize;
        match (rtype, rdlen) {
            (1, 4) => {
                if let Some(b) = buf.get(rdata_at..rdata_at + 4) {
                    resolved.push(IpAddr::V4(Ipv4Addr::new(b[0], b[1], b[2], b[3])));
                }
            }
            (28, 16) => {
                if let Some(b) = buf.get(rdata_at..rdata_at + 16) {
                    let mut a = [0u8; 16];
                    a.copy_from_slice(b);
                    resolved.push(IpAddr::V6(Ipv6Addr::from(a)));
                }
            }
            _ => {}
        }
        pos = rdata_at + rdlen;
        if pos > buf.len() {
            break;
        }
    }

    Ok(Packet { id, is_response, rcode, question: Question { name, qtype }, resolved, truncated_capture })
}

/// Behaviour 3: who really asked.
///
/// A query to the systemd-resolved stub is sent BY the asking process to
/// 127.0.0.53; resolved then makes its own upstream query. Attributing the
/// upstream one to resolved is technically true and useless — "systemd-
/// resolved looked up evil.test" names no culprit. The asking process is
/// carried through instead.
pub fn attribute(
    dest_ip: &str,
    asking_pid: u32,
    asking_comm: &str,
    resolver_pid: u32,
    resolver_comm: &str,
) -> (u32, String, bool) {
    if STUB_RESOLVERS.contains(&dest_ip) {
        (asking_pid, asking_comm.to_string(), true)
    } else if resolver_comm == "systemd-resolve" || resolver_comm == "systemd-resolved" {
        // An upstream query made BY resolved on someone's behalf: the asking
        // process is the one the pairing cache remembers.
        (asking_pid, asking_comm.to_string(), true)
    } else {
        (resolver_pid, resolver_comm.to_string(), false)
    }
}

/// Behaviour 1: the query event.
pub fn query_event(p: &Packet, pid: u32, comm: &str, flow: &str, via_stub: bool, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "dns", "type": "protocol",
                  "action": "query", "outcome": "success", "module": "capture.dns"},
        "process": {"pid": pid, "name": comm},
        "dns": {"id": p.id,
                "question": {"name": p.question.name, "type": qtype_name(p.question.qtype)}},
        "network": {"transport": "udp", "community_id": flow},
        "symbiot": {"tags": if via_stub { vec!["via_stub_resolver"] } else { vec![] }},
    })
}

/// Behaviour 2: the response, linked by `network.community_id`.
pub fn response_event(p: &Packet, pid: u32, comm: &str, flow: &str, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "dns", "type": "info",
                  "action": "response", "outcome": "success", "module": "capture.dns"},
        "process": {"pid": pid, "name": comm},
        "dns": {"id": p.id,
                "question": {"name": p.question.name, "type": qtype_name(p.question.qtype)},
                "response_code": rcode_name(p.rcode),
                "resolved_ip": p.resolved.iter()
                    .map(|i| crate::netevent::canonical_ip(*i)).collect::<Vec<_>>(),
                "truncated_capture": p.truncated_capture},
        "network": {"transport": "udp", "community_id": flow},
    })
}

#[derive(Debug, Clone)]
struct Pending {
    flow: String,
    pid: u32,
    comm: String,
    at_secs: u64,
    name: String,
}

/// Behaviour 2: match a response to its query by (id, 5-tuple) within 5 s.
///
/// The 5-tuple is in the key because a DNS id is 16 bits and two processes
/// asking at once collide often enough to matter; the id alone would pair the
/// wrong answer with the wrong question.
#[derive(Default)]
pub struct Pairing {
    pending: HashMap<(u16, String), Pending>,
    /// Behaviour 4's counter.
    malformed: u64,
    unmatched: u64,
}

impl Pairing {
    pub fn malformed(&self) -> u64 {
        self.malformed
    }

    pub fn unmatched(&self) -> u64 {
        self.unmatched
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    pub fn count_malformed(&mut self) {
        self.malformed += 1;
    }

    pub fn on_query(&mut self, p: &Packet, flow: &str, pid: u32, comm: &str, now_secs: u64) {
        self.pending.insert(
            (p.id, flow.to_string()),
            Pending {
                flow: flow.to_string(),
                pid,
                comm: comm.to_string(),
                at_secs: now_secs,
                name: p.question.name.clone(),
            },
        );
    }

    /// Returns `(flow, pid, comm)` for a response that matches a query inside
    /// the window, or None — in which case the response is counted as
    /// unmatched rather than attributed to a guess.
    pub fn on_response(
        &mut self,
        p: &Packet,
        flow: &str,
        now_secs: u64,
    ) -> Option<(String, u32, String)> {
        let key = (p.id, flow.to_string());
        let hit = self.pending.get(&key)?;
        if now_secs.saturating_sub(hit.at_secs) > PAIR_WINDOW_SECS {
            self.pending.remove(&key);
            self.unmatched += 1;
            return None;
        }
        // The question must agree too. A matching id and tuple with a
        // different question is a different lookup, or a spoof.
        if hit.name != p.question.name {
            self.unmatched += 1;
            return None;
        }
        let out = (hit.flow.clone(), hit.pid, hit.comm.clone());
        self.pending.remove(&key);
        Some(out)
    }

    /// Drop queries nothing answered, so the map cannot grow without bound on
    /// a machine whose resolver is down.
    pub fn expire(&mut self, now_secs: u64) -> usize {
        let before = self.pending.len();
        self.pending
            .retain(|_, v| now_secs.saturating_sub(v.at_secs) <= PAIR_WINDOW_SECS);
        let dropped = before - self.pending.len();
        self.unmatched += dropped as u64;
        dropped
    }
}
