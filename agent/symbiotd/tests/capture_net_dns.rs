//! `03-agent/02-capture-core/ebpf-network` (7) and `ebpf-dns` (5).
//!
//! These exercise the probes' USERSPACE half: address canonicalisation, the
//! loopback gate, UDP window folding, the event shapes, the DNS wire parser,
//! query/response pairing and stub attribution.
//!
//! What they do NOT cover, and the reason is not that it was forgotten: the
//! kernel attach itself and the p99 latency in behaviour 1 need root and a VM
//! with a real kernel, which this machine cannot run probes in. Every rule
//! below can be got wrong without the kernel being involved, which is why it
//! is worth testing here rather than only there.

use serde_json::Value;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use symbiotd::dnsevent::{self, DnsError, Pairing, PAIR_WINDOW_SECS, PAYLOAD_CAP};
use symbiotd::netevent::*;

const NOW: &str = "2026-10-13T10:00:00Z";

fn ip(s: &str) -> IpAddr {
    s.parse().expect("a literal address")
}

fn conn(dport: u16, proto: Proto, dir: Direction) -> Conn {
    Conn {
        pid: 4242,
        comm: "curl".into(),
        executable: Some("/usr/bin/curl".into()),
        saddr: ip("192.168.1.50"),
        sport: 54321,
        daddr: ip("140.82.121.4"),
        dport,
        proto,
        direction: dir,
    }
}

// ================================================================ ebpf-network

/// 1. An outbound TCP connect carries pid, process name, both addresses and
///    ports, and direction `outbound`.
#[test]
fn tcp_connect_event() {
    let c = conn(443, Proto::Tcp, Direction::Outbound);
    let e = connection_event(&c, Direction::Outbound, NOW);

    assert_eq!(e["event"]["category"], "network");
    assert_eq!(e["event"]["type"], "connection");
    assert_eq!(e["event"]["module"], "capture.network");
    assert_eq!(e["process"]["pid"], 4242);
    assert_eq!(e["process"]["name"], "curl");
    assert_eq!(e["process"]["executable"], "/usr/bin/curl");
    assert_eq!(e["source"]["ip"], "192.168.1.50");
    assert_eq!(e["source"]["port"], 54321);
    assert_eq!(e["destination"]["ip"], "140.82.121.4");
    assert_eq!(e["destination"]["port"], 443);
    assert_eq!(e["network"]["direction"], "outbound");
    assert_eq!(e["network"]["transport"], "tcp");
    assert_eq!(e["@timestamp"], NOW);

    // Source and destination must not be swapped — the whole event is about
    // which way the connection went.
    assert_ne!(e["source"]["ip"], e["destination"]["ip"]);
    assert_ne!(e["source"]["port"], e["destination"]["port"]);
}

/// 2. An accepted inbound connection is `inbound`, with the accepting process.
#[test]
fn tcp_accept_event() {
    let mut c = conn(22, Proto::Tcp, Direction::Inbound);
    c.comm = "sshd".into();
    c.executable = Some("/usr/sbin/sshd".into());
    c.saddr = ip("192.168.1.50");
    c.sport = 22;
    c.daddr = ip("203.0.113.7");
    c.dport = 51000;

    let e = connection_event(&c, Direction::Inbound, NOW);
    assert_eq!(e["network"]["direction"], "inbound");
    assert_eq!(e["process"]["name"], "sshd", "the ACCEPTING process, not the peer");
    assert_eq!(e["source"]["port"], 22);

    // Inbound and outbound must be distinguishable, or an incoming SSH login
    // looks like an outgoing one.
    let out = connection_event(&conn(443, Proto::Tcp, Direction::Outbound), Direction::Outbound, NOW);
    assert_ne!(e["network"]["direction"], out["network"]["direction"]);

    // Both halves of one flow share a community_id, so the pair can be joined.
    let mut reverse = c.clone();
    std::mem::swap(&mut reverse.saddr, &mut reverse.daddr);
    std::mem::swap(&mut reverse.sport, &mut reverse.dport);
    assert_eq!(community_id(&c), community_id(&reverse),
               "both directions of one flow must produce the same id");
}

/// 3. On close, total bytes each way and the duration.
#[test]
fn tcp_close_bytes() {
    let c = conn(443, Proto::Tcp, Direction::Outbound);
    let e = end_event(&c, 1_234, 98_765, 4_200, NOW);

    assert_eq!(e["event"]["type"], "end");
    assert_eq!(e["event"]["action"], "close");
    assert_eq!(e["source"]["bytes"], 1_234, "sent");
    assert_eq!(e["destination"]["bytes"], 98_765, "received");
    assert_eq!(e["network"]["bytes"], 1_234 + 98_765, "the total is the sum, not one side");
    // ECS carries duration in NANOSECONDS; reporting ms in that field would
    // make every connection look a million times shorter.
    assert_eq!(e["event"]["duration"], 4_200u64 * 1_000_000);

    // Sent and received must not be conflated: "uploaded 98 MB" and
    // "downloaded 98 MB" are different findings.
    assert_ne!(e["source"]["bytes"], e["destination"]["bytes"]);
    let zero = end_event(&c, 0, 0, 0, NOW);
    assert_eq!(zero["network"]["bytes"], 0, "a connection that moved nothing says zero");
}

/// 4. UDP folds into one event per (pid, 5-tuple) per 10 s window, excluding
///    port 53.
#[test]
fn udp_aggregation() {
    let mut agg = UdpAggregator::new(10);
    let c = conn(123, Proto::Udp, Direction::Outbound);

    // Five packets inside one window produce NO event yet — the point of the
    // window is that it is one event, not five.
    for t in 0..5 {
        assert!(agg.observe(&c, 100, 50, t, NOW).is_none(), "packet {t} emitted early");
    }
    assert_eq!(agg.open_windows(), 1);

    // A packet past the window closes it and reports the totals.
    let e = agg.observe(&c, 100, 50, 11, NOW).expect("the window closes");
    assert_eq!(e["network"]["packets"], 5, "{e}");
    assert_eq!(e["source"]["bytes"], 500);
    assert_eq!(e["destination"]["bytes"], 250);
    assert_eq!(e["network"]["bytes"], 750);
    assert_eq!(e["network"]["window_secs"], 10, "the event says it is an aggregate");
    assert_eq!(e["network"]["transport"], "udp");

    // A DIFFERENT 5-tuple is its own bucket, so two flows are not merged.
    let mut other = c.clone();
    other.dport = 1194;
    agg.observe(&other, 10, 10, 11, NOW);
    assert_eq!(agg.open_windows(), 2);
    let flushed = agg.flush_all(NOW);
    assert_eq!(flushed.len(), 2);
    let ports: Vec<u64> = flushed.iter()
        .map(|e| e["destination"]["port"].as_u64().expect("port")).collect();
    assert_eq!(ports, vec![123, 1194], "each tuple keeps its own totals");

    // A different PID on the same tuple is also its own bucket: the whole
    // point of the rollup is per-process attribution.
    let mut agg = UdpAggregator::new(10);
    let mut p2 = c.clone();
    p2.pid = 9999;
    agg.observe(&c, 1, 0, 0, NOW);
    agg.observe(&p2, 1, 0, 0, NOW);
    assert_eq!(agg.open_windows(), 2, "pid is part of the key");

    // Port 53 is EXCLUDED and counted, in both directions, or every lookup
    // would be counted twice — once here and once by the DNS probe.
    let mut agg = UdpAggregator::new(10);
    let mut dns = c.clone();
    dns.dport = 53;
    assert!(agg.observe(&dns, 60, 120, 0, NOW).is_none());
    let mut from_dns = c.clone();
    from_dns.sport = 53;
    assert!(agg.observe(&from_dns, 60, 120, 0, NOW).is_none());
    assert_eq!(agg.open_windows(), 0, "no bucket is opened for DNS");
    assert_eq!(agg.excluded_dns(), 2, "and it is counted, not silently dropped");

    // A quiet flow's last window is not lost at shutdown.
    let mut agg = UdpAggregator::new(10);
    agg.observe(&c, 7, 7, 0, NOW);
    assert_eq!(agg.flush_expired(100, NOW).len(), 1, "an expired window flushes");
    assert_eq!(agg.open_windows(), 0);
    agg.observe(&c, 7, 7, 200, NOW);
    assert!(agg.flush_expired(201, NOW).is_empty(), "a live window is not flushed early");
    assert_eq!(agg.flush_all(NOW).len(), 1, "shutdown flushes it anyway");
}

/// 5. Loopback is `internal`, and only emitted when include_loopback is on.
#[test]
fn loopback_filtered() {
    let mut c = conn(8080, Proto::Tcp, Direction::Outbound);
    c.saddr = ip("127.0.0.1");
    c.daddr = ip("127.0.0.1");

    // Default OFF: dropped entirely. On a developer machine loopback is most
    // of the traffic, so a stream of suppressed markers would be as unusable
    // as the traffic itself.
    assert_eq!(loopback_gate(&c, false), None, "default is to drop loopback");

    // ON: emitted as `internal`, not as outbound.
    assert_eq!(loopback_gate(&c, true), Some(Direction::Internal));
    let e = connection_event(&c, Direction::Internal, NOW);
    assert_eq!(e["network"]["direction"], "internal");

    // IPv6 loopback and v4-mapped loopback count too.
    let mut v6 = c.clone();
    v6.daddr = ip("::1");
    assert_eq!(loopback_gate(&v6, false), None, "::1 is loopback");
    let mut mapped = c.clone();
    mapped.daddr = ip("::ffff:127.0.0.1");
    assert_eq!(loopback_gate(&mapped, false), None, "a v4-mapped loopback is loopback");

    // Either END being loopback is enough.
    let mut src_only = conn(80, Proto::Tcp, Direction::Outbound);
    src_only.saddr = ip("127.0.0.1");
    assert_eq!(loopback_gate(&src_only, false), None);

    // Real traffic is UNAFFECTED by the setting, which is the half that would
    // break silently: a gate that dropped everything would pass the
    // assertions above.
    let real = conn(443, Proto::Tcp, Direction::Outbound);
    assert_eq!(loopback_gate(&real, false), Some(Direction::Outbound));
    assert_eq!(loopback_gate(&real, true), Some(Direction::Outbound),
               "turning loopback on must not relabel real traffic as internal");

    // A link-local address is not loopback.
    let mut ll = conn(443, Proto::Tcp, Direction::Outbound);
    ll.daddr = ip("169.254.1.1");
    assert_eq!(loopback_gate(&ll, false), Some(Direction::Outbound));
}

/// 6. IPv6 in compressed canonical form; IPv4-mapped IPv6 as IPv4.
#[test]
fn ip_canonical_form() {
    // Compressed, lower case, no leading zeros.
    assert_eq!(canonical_ip(ip("2001:0db8:0000:0000:0000:0000:0000:0001")), "2001:db8::1");
    assert_eq!(canonical_ip(ip("2001:DB8::1")), "2001:db8::1");
    assert_eq!(canonical_ip(ip("fe80::1")), "fe80::1");
    assert_eq!(canonical_ip(ip("::1")), "::1", "loopback stays v6, it is not a v4 address");
    assert_eq!(canonical_ip(ip("::")), "::", "unspecified stays v6");

    // A v4-MAPPED address is written as IPv4. Reporting it as v6 would make
    // one host appear as two destinations in the cache and on the Globe.
    assert_eq!(canonical_ip(ip("::ffff:140.82.121.4")), "140.82.121.4");
    assert_eq!(canonical_ip(ip("::ffff:8c52:7904")), "140.82.121.4");

    // v4 is untouched.
    assert_eq!(canonical_ip(ip("140.82.121.4")), "140.82.121.4");

    // The probe hands up 16 bytes plus a family.
    let mut b = [0u8; 16];
    b[..4].copy_from_slice(&[140, 82, 121, 4]);
    assert_eq!(addr_from_probe(2, &b), IpAddr::V4(Ipv4Addr::new(140, 82, 121, 4)));
    let v6b = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1).octets();
    assert_eq!(canonical_ip(addr_from_probe(10, &v6b)), "2001:db8::1");
    // An unknown family must not be reported as a real address.
    assert_eq!(addr_from_probe(99, &b), IpAddr::V4(Ipv4Addr::UNSPECIFIED));

    // And the same address in either family produces the same string, which
    // is what makes the destinations cache able to key on it.
    assert_eq!(canonical_ip(ip("::ffff:1.2.3.4")), canonical_ip(ip("1.2.3.4")));
}

/// 7. A new listening socket produces `network/start` with port and process.
#[test]
fn listen_event_test() {
    let e = listen_event(900, "nginx", Some("/usr/sbin/nginx"), ip("0.0.0.0"), 8080, NOW);
    assert_eq!(e["event"]["category"], "network");
    assert_eq!(e["event"]["type"], "start");
    assert_eq!(e["event"]["action"], "listen");
    assert_eq!(e["process"]["pid"], 900);
    assert_eq!(e["process"]["name"], "nginx");
    assert_eq!(e["source"]["port"], 8080);
    assert_eq!(e["source"]["ip"], "0.0.0.0");

    // A v6 listener is canonicalised like any other address.
    let e6 = listen_event(900, "nginx", None, ip("::"), 8080, NOW);
    assert_eq!(e6["source"]["ip"], "::");

    // It must not be the same type as a connection, or the System Map would
    // draw an outbound arc for every listening port.
    let c = connection_event(&conn(443, Proto::Tcp, Direction::Outbound), Direction::Outbound, NOW);
    assert_ne!(e["event"]["type"], c["event"]["type"]);
}

// ==================================================================== ebpf-dns

/// Build a DNS query packet for `name`.
fn query_packet(id: u16, name: &str, qtype: u16) -> Vec<u8> {
    let mut p = Vec::new();
    p.extend_from_slice(&id.to_be_bytes());
    p.extend_from_slice(&0x0100u16.to_be_bytes()); // standard query, RD
    p.extend_from_slice(&1u16.to_be_bytes()); // qdcount
    p.extend_from_slice(&0u16.to_be_bytes()); // ancount
    p.extend_from_slice(&0u16.to_be_bytes());
    p.extend_from_slice(&0u16.to_be_bytes());
    for label in name.split('.') {
        p.push(label.len() as u8);
        p.extend_from_slice(label.as_bytes());
    }
    p.push(0);
    p.extend_from_slice(&qtype.to_be_bytes());
    p.extend_from_slice(&1u16.to_be_bytes()); // IN
    p
}

/// Build a response with A answers.
fn response_packet(id: u16, name: &str, rcode: u8, ips: &[[u8; 4]]) -> Vec<u8> {
    let mut p = query_packet(id, name, 1);
    p[2..4].copy_from_slice(&(0x8180u16 | rcode as u16).to_be_bytes());
    p[6..8].copy_from_slice(&(ips.len() as u16).to_be_bytes());
    for octets in ips {
        p.extend_from_slice(&0xC00Cu16.to_be_bytes()); // pointer to the question
        p.extend_from_slice(&1u16.to_be_bytes()); // A
        p.extend_from_slice(&1u16.to_be_bytes()); // IN
        p.extend_from_slice(&300u32.to_be_bytes()); // ttl
        p.extend_from_slice(&4u16.to_be_bytes()); // rdlength
        p.extend_from_slice(octets);
    }
    p
}

/// 1. A query to port 53 produces `dns/protocol` with the name, the type and
///    the process.
#[test]
fn dns_query_event() {
    let raw = query_packet(0x1234, "updates.example.com", 1);
    let p = dnsevent::parse(&raw).expect("a well-formed query parses");
    assert_eq!(p.id, 0x1234);
    assert!(!p.is_response);
    assert_eq!(p.question.name, "updates.example.com");
    assert_eq!(p.question.qtype, 1);

    let e = dnsevent::query_event(&p, 4242, "firefox", "flow-1", false, NOW);
    assert_eq!(e["event"]["category"], "dns");
    assert_eq!(e["event"]["type"], "protocol");
    assert_eq!(e["event"]["module"], "capture.dns");
    assert_eq!(e["dns"]["question"]["name"], "updates.example.com");
    // The TYPE is a name, not a number: "1" is not a plain-language layer.
    assert_eq!(e["dns"]["question"]["type"], "A");
    assert_eq!(e["process"]["pid"], 4242);
    assert_eq!(e["process"]["name"], "firefox");
    assert_eq!(e["network"]["community_id"], "flow-1");

    // AAAA and the rest are named too.
    let aaaa = dnsevent::parse(&query_packet(1, "example.com", 28)).expect("aaaa");
    assert_eq!(dnsevent::query_event(&aaaa, 1, "x", "f", false, NOW)["dns"]["question"]["type"], "AAAA");
    assert_eq!(dnsevent::qtype_name(65), "HTTPS");
    assert_eq!(dnsevent::qtype_name(9999), "UNKNOWN", "an unknown type is not silently an A");
}

/// 2. The response is linked to its query by community_id, within 5 s, and
///    carries the response code and resolved addresses.
#[test]
fn dns_response_linked() {
    let mut pair = Pairing::default();
    let q = dnsevent::parse(&query_packet(0x1234, "example.com", 1)).expect("query");
    pair.on_query(&q, "flow-1", 4242, "firefox", 100);
    assert_eq!(pair.pending(), 1);

    let r = dnsevent::parse(&response_packet(0x1234, "example.com", 0, &[[93, 184, 216, 34]]))
        .expect("response");
    assert!(r.is_response);
    let (flow, pid, comm) = pair.on_response(&r, "flow-1", 102).expect("it pairs inside 5 s");
    assert_eq!(flow, "flow-1", "the link is the community_id");
    assert_eq!(pid, 4242, "and the response inherits the QUERY's process");
    assert_eq!(comm, "firefox");
    assert_eq!(pair.pending(), 0, "a paired query is removed, so it cannot pair twice");

    let e = dnsevent::response_event(&r, pid, &comm, &flow, NOW);
    assert_eq!(e["event"]["type"], "info", "the response is dns/info, not dns/protocol");
    assert_eq!(e["dns"]["response_code"], "NOERROR");
    assert_eq!(e["dns"]["resolved_ip"][0], "93.184.216.34");
    assert_eq!(e["network"]["community_id"], "flow-1");

    // NXDOMAIN is reported by name, and an empty answer list is empty rather
    // than absent.
    let nx = dnsevent::parse(&response_packet(7, "nope.example", 3, &[])).expect("nxdomain");
    let e = dnsevent::response_event(&nx, 1, "x", "f", NOW);
    assert_eq!(e["dns"]["response_code"], "NXDOMAIN");
    assert_eq!(e["dns"]["resolved_ip"].as_array().expect("array").len(), 0);

    // Past the window it does NOT pair — a 6-second-old query and this
    // response are not known to be related.
    let mut pair = Pairing::default();
    pair.on_query(&q, "flow-1", 4242, "firefox", 100);
    assert!(pair.on_response(&r, "flow-1", 100 + PAIR_WINDOW_SECS + 1).is_none());
    assert_eq!(pair.unmatched(), 1, "and it is counted");

    // A different flow with the SAME id does not pair: a DNS id is 16 bits
    // and two processes asking at once collide often enough to matter.
    let mut pair = Pairing::default();
    pair.on_query(&q, "flow-1", 4242, "firefox", 100);
    assert!(pair.on_response(&r, "flow-OTHER", 101).is_none(),
            "the 5-tuple is part of the key, not just the id");
    assert_eq!(pair.pending(), 1, "the real query is still waiting");

    // The same id and flow but a DIFFERENT question is a different lookup.
    let other = dnsevent::parse(&response_packet(0x1234, "evil.test", 0, &[[1, 2, 3, 4]]))
        .expect("other");
    assert!(pair.on_response(&other, "flow-1", 101).is_none(),
            "a matching id with the wrong question must not pair");

    // Queries nothing answers are expired, so the map cannot grow forever on
    // a machine whose resolver is down.
    let mut pair = Pairing::default();
    pair.on_query(&q, "flow-1", 1, "x", 100);
    assert_eq!(pair.expire(101), 0, "a live query is kept");
    assert_eq!(pair.expire(200), 1, "a stale one is dropped");
    assert_eq!(pair.pending(), 0);
}

/// 3. A query to 127.0.0.53 is attributed to the asking process, not to
///    systemd-resolved.
#[test]
fn stub_attribution() {
    let (pid, comm, via) = dnsevent::attribute("127.0.0.53", 4242, "firefox", 700, "systemd-resolve");
    assert_eq!(pid, 4242, "the asking process, not the stub");
    assert_eq!(comm, "firefox");
    assert!(via, "and the event says it went via the stub");

    // 127.0.0.54 is the same stub on a different port set.
    let (pid, _, _) = dnsevent::attribute("127.0.0.54", 4242, "firefox", 700, "systemd-resolve");
    assert_eq!(pid, 4242);

    // The upstream query resolved makes on someone's behalf is attributed to
    // the asker too: "systemd-resolved looked up evil.test" names no culprit.
    let (pid, comm, via) = dnsevent::attribute("1.1.1.1", 4242, "firefox", 700, "systemd-resolved");
    assert_eq!(pid, 4242);
    assert_eq!(comm, "firefox");
    assert!(via);

    // A process talking to a real resolver DIRECTLY keeps its own identity —
    // the rule must not rewrite every DNS event to one process.
    let (pid, comm, via) = dnsevent::attribute("1.1.1.1", 4242, "firefox", 4242, "firefox");
    assert_eq!(pid, 4242);
    assert_eq!(comm, "firefox");
    assert!(!via, "nothing was via the stub here");

    // And a third process querying an external resolver is itself.
    let (pid, comm, _) = dnsevent::attribute("8.8.8.8", 0, "", 555, "dig");
    assert_eq!((pid, comm.as_str()), (555, "dig"));

    let e = dnsevent::query_event(
        &dnsevent::parse(&query_packet(1, "example.com", 1)).expect("q"),
        4242, "firefox", "f", true, NOW);
    assert_eq!(e["symbiot"]["tags"][0], "via_stub_resolver");
}

/// 4. Malformed packets are dropped with a counter and never crash the parser.
#[test]
fn parser_fuzz_safe() {
    let mut pair = Pairing::default();

    // Named malformed shapes, each with the error it should produce.
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("empty", vec![]),
        ("one byte", vec![0]),
        ("header only", vec![0; 12]),
        ("header, no question", vec![0x12, 0x34, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0]),
        ("label runs off the end", {
            let mut p = vec![0x12, 0x34, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0];
            p.push(200);
            p.extend_from_slice(b"short");
            p
        }),
        ("reserved label bits", {
            let mut p = vec![0x12, 0x34, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0];
            p.push(0x40);
            p.push(0);
            p
        }),
        ("pointer loop onto itself", {
            let mut p = vec![0x12, 0x34, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0];
            p.extend_from_slice(&0xC00Cu16.to_be_bytes()); // points at itself
            p
        }),
        ("forward pointer", {
            let mut p = vec![0x12, 0x34, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0];
            p.extend_from_slice(&0xC020u16.to_be_bytes()); // points past itself
            p.extend_from_slice(&[0; 32]);
            p
        }),
        ("pointer into the header", {
            let mut p = vec![0x12, 0x34, 0x01, 0, 0, 1, 0, 0, 0, 0, 0, 0];
            p.extend_from_slice(&0xC000u16.to_be_bytes());
            p
        }),
        ("qdcount zero", {
            let mut p = query_packet(1, "example.com", 1);
            p[4..6].copy_from_slice(&0u16.to_be_bytes());
            p
        }),
        ("truncated after the name", {
            let mut p = query_packet(1, "example.com", 1);
            p.truncate(p.len() - 3);
            p
        }),
        ("ancount lies", {
            let mut p = response_packet(1, "example.com", 0, &[[1, 2, 3, 4]]);
            p[6..8].copy_from_slice(&50u16.to_be_bytes());
            p
        }),
    ];

    for (name, raw) in &cases {
        // The contract is that it RETURNS, for every input. A panic here is
        // the failure this test exists for.
        let r = dnsevent::parse(raw);
        if r.is_err() {
            pair.count_malformed();
        }
        // "ancount lies" is recoverable: the question is still good and the
        // answer walk stops. Everything else must be an error.
        if *name == "ancount lies" {
            let p = r.as_ref().expect("the question is still usable");
            assert_eq!(p.question.name, "example.com");
            assert_eq!(p.resolved.len(), 1, "it reports what it actually read");
        } else {
            assert!(r.is_err(), "{name:?} should be rejected, got {r:?}");
        }
    }
    assert_eq!(pair.malformed(), (cases.len() - 1) as u64, "every rejection is counted");

    // A systematic sweep: every truncation of a valid packet, every single
    // byte flipped to a few hostile values, and random noise. None may panic.
    let good = response_packet(0x1234, "a.very.long.name.example.com", 0, &[[1, 2, 3, 4]]);
    for cut in 0..=good.len() {
        let _ = dnsevent::parse(&good[..cut]);
    }
    for i in 0..good.len() {
        for v in [0x00u8, 0x01, 0x3f, 0x40, 0x80, 0xc0, 0xc1, 0xff] {
            let mut m = good.clone();
            m[i] = v;
            let _ = dnsevent::parse(&m);
        }
    }
    // Deterministic pseudo-random noise, so a failure is reproducible.
    let mut seed = 0x9E3779B97F4A7C15u64;
    for _ in 0..4_000 {
        let mut buf = Vec::with_capacity(64);
        for _ in 0..64 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            buf.push((seed >> 33) as u8);
        }
        let _ = dnsevent::parse(&buf);
    }

    // And the parser still works afterwards — a "safe" parser that rejects
    // everything would pass every assertion above.
    let p = dnsevent::parse(&good).expect("the valid packet still parses");
    assert_eq!(p.question.name, "a.very.long.name.example.com");

    assert_eq!(dnsevent::parse(&[]), Err(DnsError::Truncated));
    assert_eq!(dnsevent::parse(&[0; 12]), Err(DnsError::NoQuestion));
}

/// 5. Payload reads are capped at 512 bytes.
#[test]
fn payload_cap() {
    assert_eq!(PAYLOAD_CAP, 512, "the cap the BPF program uses");

    // A packet at the cap parses, and says it was capped so a reader knows
    // the answer list may be short rather than genuinely empty.
    let mut many: Vec<[u8; 4]> = Vec::new();
    for i in 0..40u8 {
        many.push([93, 184, 216, i]);
    }
    let big = response_packet(1, "example.com", 0, &many);
    assert!(big.len() > PAYLOAD_CAP, "the fixture must exceed the cap, is {}", big.len());

    let p = dnsevent::parse(&big).expect("a capped packet is not malformed");
    assert!(p.truncated_capture, "it must say it was cut");
    assert_eq!(p.question.name, "example.com", "the question survives the cap");
    assert!(!p.resolved.is_empty(), "the answers it did read are kept");
    assert!(
        p.resolved.len() < many.len(),
        "it cannot have read all {} answers from 512 bytes, got {}",
        many.len(), p.resolved.len()
    );

    // Under the cap, nothing is marked truncated — otherwise the flag would
    // be meaningless.
    let small = response_packet(1, "example.com", 0, &[[1, 2, 3, 4]]);
    assert!(small.len() < PAYLOAD_CAP);
    let p = dnsevent::parse(&small).expect("parses");
    assert!(!p.truncated_capture);
    assert_eq!(p.resolved.len(), 1);

    // The flag reaches the event, so the App can show it.
    let e = dnsevent::response_event(
        &dnsevent::parse(&big).expect("big"), 1, "x", "f", NOW);
    assert_eq!(e["dns"]["truncated_capture"], true, "{e}");

    // Bytes past the cap are never read: a 4 KB packet behaves exactly like
    // its first 512 bytes.
    let mut padded = big.clone();
    padded.resize(4096, 0xFF);
    let a = dnsevent::parse(&big[..PAYLOAD_CAP]).expect("capped");
    let b = dnsevent::parse(&padded).expect("padded");
    assert_eq!(a.question.name, b.question.name);
    assert_eq!(a.resolved, b.resolved, "the padding changed nothing");
}

/// The two modules agree about addresses: a DNS-resolved IP and a connection
/// to it must produce the same string, or the Globe draws two destinations.
#[test]
fn dns_and_network_agree_on_addresses() {
    let r = dnsevent::parse(&response_packet(1, "example.com", 0, &[[93, 184, 216, 34]]))
        .expect("response");
    let e = dnsevent::response_event(&r, 1, "x", "f", NOW);
    let resolved = e["dns"]["resolved_ip"][0].as_str().expect("ip").to_string();

    let mut c = conn(443, Proto::Tcp, Direction::Outbound);
    c.daddr = ip("93.184.216.34");
    let ce: Value = connection_event(&c, Direction::Outbound, NOW);
    assert_eq!(resolved, ce["destination"]["ip"].as_str().expect("ip"));
}
