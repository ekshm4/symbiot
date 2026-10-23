//! `03-agent/03-event-pipeline/known-destinations-cache`, all ten tests.

use rusqlite::Connection;
use std::time::{Duration, Instant};
use symbiotd::destinations::*;

fn obs<'a>(ip: &'a str, now: &'a str) -> Observation<'a> {
    Observation {
        ip,
        now,
        bytes_out: 0,
        bytes_in: 0,
        country: None,
        city: None,
        asn: None,
        as_org: None,
        program: None,
        domain: None,
        signals: Signals::default(),
    }
}

// ------------------------------------------------- 1. upsert_fields_complete

#[test]
fn upsert_fields_complete() {
    let mut t = Table::default();
    let mut o = obs("91.207.4.18", "2026-10-08T10:00:00Z");
    o.bytes_out = 400;
    o.bytes_in = 120;
    o.country = Some("RU");
    o.city = Some("Moscow");
    o.asn = Some(64496);
    o.as_org = Some("Example AS");
    o.program = Some(Program { executable: "/usr/bin/curl".into(), hash: Some("ab".into()) });
    o.domain = Some("bad.example");
    t.observe(o);

    // A second connection from the same program to the same host.
    let mut o2 = obs("91.207.4.18", "2026-10-08T10:00:05Z");
    o2.bytes_out = 100;
    o2.program = Some(Program { executable: "/usr/bin/curl".into(), hash: Some("ab".into()) });
    o2.domain = Some("bad.example");
    t.observe(o2);

    let r = t.get("91.207.4.18").expect("record");
    assert_eq!(r.first_seen, "2026-10-08T10:00:00Z");
    assert_eq!(r.last_seen, "2026-10-08T10:00:05Z", "last_seen must advance");
    // Behaviour 1: counted per new CONNECTION, not per packet — two
    // observations, two.
    assert_eq!(r.times_seen, 2);
    assert_eq!(r.bytes_out, 500, "bytes accumulate");
    assert_eq!(r.bytes_in, 120);
    assert_eq!(r.country.as_deref(), Some("RU"));
    assert_eq!(r.city.as_deref(), Some("Moscow"));
    assert_eq!(r.asn, Some(64496));
    assert_eq!(r.as_org.as_deref(), Some("Example AS"));
    // Sets, not lists: the same program and domain twice is one of each, or a
    // long-lived record grows without bound.
    assert_eq!(r.domains, vec!["bad.example"]);
    assert_eq!(r.programs.len(), 1);

    // A second program IS added.
    let mut o3 = obs("91.207.4.18", "2026-10-08T10:00:06Z");
    o3.program = Some(Program { executable: "/usr/bin/wget".into(), hash: None });
    t.observe(o3);
    assert_eq!(t.get("91.207.4.18").unwrap().programs.len(), 2);
    assert_eq!(DOMAIN_WINDOW, Duration::from_secs(300));
}

// ------------------------------------------------- 2. private_ranges_grouped

#[test]
fn private_ranges_grouped() {
    for ip in ["10.0.0.5", "192.168.1.1", "172.16.0.9", "169.254.1.1", "127.0.0.1",
               "::1", "fd00::1", "fe80::1"] {
        assert!(is_private(ip), "{ip} must be private");
    }
    for ip in ["91.207.4.18", "8.8.8.8", "2001:db8::1", "172.32.0.1"] {
        assert!(!is_private(ip), "{ip} must be public");
    }

    let mut t = Table::default();
    for ip in ["10.0.0.5", "10.0.0.6", "192.168.1.1"] {
        t.observe(obs(ip, "2026-10-08T10:00:00Z"));
    }
    t.observe(obs("127.0.0.1", "2026-10-08T10:00:00Z"));
    t.observe(obs("91.207.4.18", "2026-10-08T10:00:00Z"));

    // Behaviour 2: one record per range, never separate map points. Three
    // private hosts collapse into one, loopback is its own bucket, and the
    // public address stands alone.
    assert_eq!(t.get("local network").unwrap().times_seen, 3);
    assert_eq!(t.get("local network (loopback)").unwrap().times_seen, 1);
    assert!(t.get("10.0.0.5").is_none(), "a LAN host must not get its own record");
    assert_eq!(t.len(), 3);

    // No geo lookup for a private range, so nothing fills it with the
    // gateway's country.
    let mut o = obs("10.0.0.7", "2026-10-08T10:00:01Z");
    o.country = Some("DE");
    o.city = Some("Berlin");
    t.observe(o);
    let agg = t.get("local network").unwrap();
    assert!(agg.aggregate);
    assert_eq!(agg.country, None, "a private range must not carry a country");
}

// -------------------------------------------------------- 3. verdict_rules

#[test]
fn verdict_rules() {
    // Behaviour 3, every branch and the precedence between them.
    assert_eq!(computed_verdict(Signals::default()), Verdict::Ok);
    assert_eq!(
        computed_verdict(Signals { open_act_now: true, ..Default::default() }),
        Verdict::Flagged
    );
    assert_eq!(
        computed_verdict(Signals { ioc_hit: true, ..Default::default() }),
        Verdict::Flagged
    );
    assert_eq!(
        computed_verdict(Signals { open_watch: true, ..Default::default() }),
        Verdict::Watch
    );
    assert_eq!(
        computed_verdict(Signals { first_country_for_program: true, ..Default::default() }),
        Verdict::Watch
    );
    // ACT NOW beats WATCH. The other order would paint a flagged destination
    // as merely worth watching.
    assert_eq!(
        computed_verdict(Signals {
            open_act_now: true,
            open_watch: true,
            ..Default::default()
        }),
        Verdict::Flagged
    );

    let mut t = Table::default();
    let mut o = obs("8.8.8.8", "2026-10-08T10:00:00Z");
    o.signals.open_watch = true;
    let up = t.observe(o);
    assert_eq!(up.verdict, Verdict::Watch);
    assert_eq!(t.verdict("8.8.8.8"), Some(Verdict::Watch));
}

// --------------------------------------------- 4. human_override_and_reopen

#[test]
fn human_override_and_reopen() {
    let mut t = Table::default();
    let mut o = obs("91.207.4.18", "2026-10-08T10:00:00Z");
    o.signals.open_watch = true;
    t.observe(o);
    assert_eq!(t.verdict("91.207.4.18"), Some(Verdict::Watch));

    // A person says it is fine; that overrides the computed verdict.
    t.set_verdict("91.207.4.18", Verdict::Ok, "ek", "2026-10-08T10:05:00Z");
    assert_eq!(t.verdict("91.207.4.18"), Some(Verdict::Ok));
    // And it HOLDS across further observations that would compute watch.
    let mut o = obs("91.207.4.18", "2026-10-08T10:06:00Z");
    o.signals.open_watch = true;
    let up = t.observe(o);
    assert_eq!(up.verdict, Verdict::Ok, "a human verdict must survive a recompute");
    assert!(!up.reopened);

    // An ACT NOW alert re-opens it, and the record SAYS so — silently
    // changing colour would leave the person who set it wondering whether it
    // took.
    let mut o = obs("91.207.4.18", "2026-10-08T11:00:00Z");
    o.signals.open_act_now = true;
    let up = t.observe(o);
    assert!(up.reopened);
    assert_eq!(up.verdict, Verdict::Flagged);
    let r = t.get("91.207.4.18").unwrap();
    assert!(r.human_verdict.is_none(), "the override is cleared, not kept and ignored");
    assert_eq!(r.reopened.as_deref(), Some("2026-10-08T11:00:00Z"));
    assert!(
        r.history.iter().any(|h| h["note"].as_str().is_some_and(|n| n.contains("re-opened"))),
        "{:?}", r.history
    );

    // A WATCH alert must NOT re-open it: only ACT NOW does, or an override
    // would never survive anything.
    t.set_verdict("91.207.4.18", Verdict::Ok, "ek", "2026-10-08T11:05:00Z");
    let mut o = obs("91.207.4.18", "2026-10-08T11:06:00Z");
    o.signals.open_watch = true;
    assert!(!t.observe(o).reopened);
    assert_eq!(t.verdict("91.207.4.18"), Some(Verdict::Ok));
}

// ------------------------------------------- 5. persist_and_retention

#[test]
fn persist_and_retention() {
    let conn = Connection::open_in_memory().expect("db");
    let mut t = Table::new(100, 90);
    let mut o = obs("91.207.4.18", "2026-10-08T10:00:00Z");
    o.country = Some("RU");
    o.program = Some(Program { executable: "/usr/bin/curl".into(), hash: Some("ab".into()) });
    o.domain = Some("bad.example");
    o.signals.ioc_hit = true;
    t.observe(o);
    t.set_verdict("91.207.4.18", Verdict::Watch, "ek", "2026-10-08T10:01:00Z");
    t.observe(obs("10.0.0.1", "2026-10-08T10:02:00Z"));

    assert_eq!(t.save(&conn).expect("save"), 2);
    let back = Table::load(&conn, 100, 90).expect("load");
    assert_eq!(back.len(), 2);
    let r = back.get("91.207.4.18").expect("survived");
    assert_eq!(r.country.as_deref(), Some("RU"));
    assert_eq!(r.domains, vec!["bad.example"]);
    assert_eq!(r.programs[0].executable, "/usr/bin/curl");
    // The HUMAN verdict must survive, or behaviour 4's override is lost the
    // first time the Agent stops.
    assert_eq!(r.human_verdict, Some(Verdict::Watch));
    assert_eq!(back.verdict("91.207.4.18"), Some(Verdict::Watch));
    assert!(back.get("local network").unwrap().aggregate);

    // Behaviour 5's retention drops what has not been seen since the cutoff,
    // and keeps what has.
    let mut t2 = Table::new(100, 90);
    t2.observe(obs("1.1.1.1", "2026-07-01T00:00:00Z"));
    t2.observe(obs("2.2.2.2", "2026-10-07T00:00:00Z"));
    assert_eq!(t2.retain_since("2026-09-01T00:00:00Z"), 1);
    assert!(t2.get("1.1.1.1").is_none());
    assert!(t2.get("2.2.2.2").is_some(), "a recent record must not be swept");
    assert_eq!(DEFAULT_MAX_AGE_DAYS, 90);
}

// ------------------------------------- 6. eviction_protects_flagged

#[test]
fn eviction_protects_flagged() {
    let mut t = Table::new(3, 90);
    // Oldest first, all ok.
    for (i, ip) in ["1.1.1.1", "2.2.2.2", "3.3.3.3"].iter().enumerate() {
        t.observe(obs(ip, &format!("2026-10-0{}T10:00:00Z", i + 1)));
    }
    // A fourth evicts the least-recently-seen ok record.
    t.observe(obs("4.4.4.4", "2026-10-08T10:00:00Z"));
    assert_eq!(t.len(), 3);
    assert!(t.get("1.1.1.1").is_none(), "the oldest ok record goes first");
    assert_eq!(t.evictions, 1);

    // Flagged and human-verdict records are protected. The table filling up
    // must not quietly delete the findings it exists to keep.
    let mut t = Table::new(2, 90);
    let mut flagged = obs("9.9.9.9", "2026-10-01T10:00:00Z");
    flagged.signals.ioc_hit = true;
    t.observe(flagged);
    t.observe(obs("5.5.5.5", "2026-10-02T10:00:00Z"));
    t.set_verdict("5.5.5.5", Verdict::Ok, "ek", "2026-10-02T10:01:00Z");
    t.observe(obs("6.6.6.6", "2026-10-03T10:00:00Z"));

    assert!(t.get("9.9.9.9").is_some(), "a flagged record must not be evicted");
    assert!(t.get("5.5.5.5").is_some(), "a human verdict must not be evicted");
    // The newcomer is the only UNPROTECTED record, so it is the one that goes
    // — which is behaviour 6 read correctly. I first asserted the table would
    // stay over capacity instead, keeping the new record and dropping
    // nothing; that would have meant evicting a protected finding or growing
    // past the ceiling on every ok connection.
    assert!(t.get("6.6.6.6").is_none());
    assert_eq!(t.len(), 2);
    assert_eq!(t.evictions, 1);
    assert!(!t.over_capacity());

    // When NOTHING is evictable the table grows and says so, rather than
    // dropping a finding to fit.
    let mut full = Table::new(2, 90);
    for (i, ip) in ["7.7.7.7", "8.8.8.8", "9.9.9.9"].iter().enumerate() {
        let when = format!("2026-10-0{}T10:00:00Z", i + 1);
        let mut o = obs(ip, &when);
        o.signals.ioc_hit = true;
        full.observe(o);
    }
    assert_eq!(full.len(), 3, "three protected records cannot be cut to two");
    assert!(full.over_capacity());
    assert_eq!(full.evictions, 0);
    assert_eq!(DEFAULT_MAX_RECORDS, 50_000);
}

// --------------------------------------------- 7. list_and_get_tools

#[test]
fn list_and_get_tools() {
    let mut t = Table::default();
    let mut a = obs("1.1.1.1", "2026-10-08T10:00:00Z");
    a.country = Some("DE");
    a.program = Some(Program { executable: "/usr/bin/curl".into(), hash: None });
    t.observe(a);
    let mut b = obs("2.2.2.2", "2026-10-08T12:00:00Z");
    b.country = Some("RU");
    b.program = Some(Program { executable: "/usr/bin/wget".into(), hash: None });
    b.signals.ioc_hit = true;
    t.observe(b);

    // Behaviour 7: sorted by last_seen DESCENDING.
    let all = t.list(None, None, None, None, 100);
    assert_eq!(all.iter().map(|r| r.ip.as_str()).collect::<Vec<_>>(), vec!["2.2.2.2", "1.1.1.1"]);

    // Each filter narrows, and a filter that matches nothing returns nothing
    // rather than everything.
    assert_eq!(t.list(None, Some(Verdict::Flagged), None, None, 100).len(), 1);
    assert_eq!(t.list(None, Some(Verdict::Watch), None, None, 100).len(), 0);
    assert_eq!(t.list(None, None, Some("/usr/bin/curl"), None, 100)[0].ip, "1.1.1.1");
    assert_eq!(t.list(None, None, None, Some("RU"), 100)[0].ip, "2.2.2.2");
    assert_eq!(t.list(Some("2026-10-08T11:00:00Z"), None, None, None, 100).len(), 1);
    assert_eq!(t.list(None, None, Some("/usr/bin/nope"), None, 100).len(), 0);

    // The limit is honoured and clamped, so a caller cannot ask for the whole
    // table and stall the socket.
    assert_eq!(t.list(None, None, None, None, 1).len(), 1);
    assert_eq!(t.list(None, None, None, None, 0).len(), 1, "0 clamps to 1, not to everything");

    // `destinations.get`'s shape carries the programs, domains and verdict.
    let one = to_json(t.get("2.2.2.2").unwrap(), t.verdict("2.2.2.2"));
    assert_eq!(one["verdict"], "flagged");
    assert_eq!(one["verdict_source"], "computed");
    assert_eq!(one["geo"]["country"], "RU");
    assert!(one["programs"].as_array().is_some_and(|a| a.len() == 1));
}

// ------------------------------------------- 8. live_updates_throttled

#[test]
fn live_updates_throttled() {
    let mut t = Table::default();
    let t0 = Instant::now();
    // Behaviour 8: at most once per destination per second.
    assert!(t.should_publish("1.1.1.1", t0));
    assert!(!t.should_publish("1.1.1.1", t0 + Duration::from_millis(500)));
    assert!(t.should_publish("1.1.1.1", t0 + Duration::from_millis(1100)));
    // PER destination: a busy host must not silence a quiet one.
    assert!(t.should_publish("2.2.2.2", t0 + Duration::from_millis(500)));
    assert_eq!(UPDATE_THROTTLE, Duration::from_secs(1));

    // First sighting TODAY, so the Globe animates new and repeat differently.
    let mut t = Table::default();
    assert!(t.observe(obs("1.1.1.1", "2026-10-08T10:00:00Z")).first_today);
    assert!(!t.observe(obs("1.1.1.1", "2026-10-08T23:00:00Z")).first_today);
    // A new day is a first sighting again.
    assert!(t.observe(obs("1.1.1.1", "2026-10-09T00:01:00Z")).first_today);
}

// -------------------------------------------- 9. verdict_change_event

#[test]
fn verdict_change_event() {
    let mut t = Table::default();
    t.observe(obs("91.207.4.18", "2026-10-08T10:00:00Z"));
    let ev = t
        .set_verdict("91.207.4.18", Verdict::Flagged, "ek", "2026-10-08T10:05:00Z")
        .expect("an event");

    assert_eq!(ev["event"]["category"], "network");
    assert_eq!(ev["event"]["type"], "info");
    assert_eq!(ev["symbiot"]["tags"][0], "destination_verdict_change");
    // Old AND new, plus the actor: a change with only the new value cannot be
    // audited, because nobody can tell what it replaced.
    assert_eq!(ev["symbiot"]["verdict"]["from"], "ok");
    assert_eq!(ev["symbiot"]["verdict"]["to"], "flagged");
    assert_eq!(ev["symbiot"]["actor"], "ek");
    assert_eq!(ev["destination"]["ip"], "91.207.4.18");
    // The envelope's required fields are present, or the normalizer rejects it.
    for f in ["kind", "category", "type", "action", "module"] {
        assert!(!ev["event"][f].is_null(), "event.{f} missing: {ev}");
    }
    assert!(!ev["@timestamp"].is_null());

    // Setting a verdict on an unknown destination yields nothing rather than
    // inventing a record.
    let mut t2 = Table::default();
    assert!(t2.set_verdict("5.5.5.5", Verdict::Ok, "ek", "now").is_none());
}

// ------------------------------------------ 10. latency_and_no_network

#[test]
fn latency_and_no_network() {
    // Behaviour 10. The budget is 20 µs p99 per network event; what a unit
    // test can hold is the shape of it — the upsert touches no disk and no
    // socket, so there is nothing in the hot path that could block.
    let mut t = Table::new(10_000, 90);
    let mut samples = Vec::with_capacity(5_000);
    for i in 0..5_000u32 {
        let ip = format!("203.0.113.{}", i % 250);
        let now = "2026-10-08T10:00:00Z";
        let mut o = obs(&ip, now);
        o.bytes_out = 100;
        o.program = Some(Program { executable: "/usr/bin/curl".into(), hash: None });
        let t0 = Instant::now();
        t.observe(o);
        samples.push(t0.elapsed());
    }
    samples.sort();
    let p99 = samples[samples.len() * 99 / 100];
    eprintln!("upsert p99 = {p99:?} over {} samples", samples.len());
    // Generous against CI noise; it fails if the upsert ever grows a disk
    // write or a linear scan of the table.
    assert!(p99 < Duration::from_micros(500), "p99 {p99:?} is far over the 20 µs budget");

    // No network I/O: the module names no socket, no URL and no resolver. A
    // source scan, because "it did not connect during this test" is weaker —
    // it would also hold for a path this test never took.
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/destinations.rs"))
        .expect("read own source");
    let code: String = src
        .lines()
        .filter(|l| !l.trim_start().starts_with("//") && !l.trim_start().starts_with("///"))
        .collect::<Vec<_>>()
        .join("\n");
    for bad in ["TcpStream", "UdpSocket", "reqwest", "http://", "https://", "to_socket_addrs",
                "lookup_host", "connect("] {
        assert!(!code.contains(bad), "the cache must not reach the network: found {bad:?}");
    }
    // And the scan read something, so it cannot pass on an empty string.
    assert!(code.len() > 2_000, "source scan read only {} bytes", code.len());
}
