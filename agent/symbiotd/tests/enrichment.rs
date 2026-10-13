//! `03-agent/03-event-pipeline/enrichment` — the seven increment-1 behaviours.

use serde_json::json;
use std::collections::HashMap;
use std::time::Instant;
use symbiotd::enrich::*;

fn ev(ip: &str, exe: &str) -> serde_json::Value {
    json!({"destination": {"ip": ip}, "process": {"executable": exe}})
}

fn source() -> MapGeo {
    let mut m = HashMap::new();
    m.insert(
        "9.9.9.9".to_string(),
        Geo {
            country: Some("DE".into()),
            city: Some("Frankfurt".into()),
            asn: Some(64512),
            as_org: Some("Example AS".into()),
        },
    );
    MapGeo(m)
}

/// 1. Public IPs get geo and AS from the local DB; a missing DB leaves the
///    fields ABSENT and reports `unavailable`.
#[test]
fn geoip_local() {
    let mut f = FirstSeen::default();
    let mut e = ev("9.9.9.9", "/usr/bin/curl");
    let st = enrich(&mut e, &source(), &mut f, "2026-10-08");
    assert_eq!(st, GeoStatus::Available);
    assert_eq!(e["destination"]["geo"]["country_iso_code"], "DE");
    assert_eq!(e["destination"]["geo"]["city_name"], "Frankfurt");
    assert_eq!(e["destination"]["as"]["number"], 64512);
    assert_eq!(e["destination"]["as"]["organization"]["name"], "Example AS");

    // No database: the status says so and nothing is invented. An empty string
    // or a "??" country would be read downstream as a real location.
    let mut e2 = ev("9.9.9.9", "/usr/bin/curl");
    let st2 = enrich(&mut e2, &NoGeo, &mut FirstSeen::default(), "2026-10-08");
    assert_eq!(st2, GeoStatus::Unavailable);
    assert!(e2["destination"].get("geo").is_none(), "{e2:?}");
    assert!(e2["destination"].get("as").is_none(), "{e2:?}");

    // An address the DB does not know is also absent, not blank.
    let mut e3 = ev("8.8.4.4", "/usr/bin/curl");
    enrich(&mut e3, &source(), &mut FirstSeen::default(), "2026-10-08");
    assert!(e3["destination"].get("geo").is_none());
}

/// 2. Private, loopback and link-local get the local label and NO lookup.
#[test]
fn private_ip_label() {
    for ip in ["192.168.1.5", "10.0.0.1", "172.16.4.4", "127.0.0.1", "169.254.1.1", "::1", "fe80::1"] {
        let mut e = ev(ip, "/usr/bin/ssh");
        enrich(&mut e, &source(), &mut FirstSeen::default(), "2026-10-08");
        assert_eq!(
            e["destination"]["geo"]["city_name"], LOCAL_LABEL,
            "{ip} should be labelled local"
        );
        // No country for a LAN address, so no bogus first_seen:country tag.
        assert!(e["destination"]["geo"].get("country_iso_code").is_none(), "{ip}");
        assert!(e["destination"].get("as").is_none(), "{ip} must not get an AS");
    }
    // A public address must NOT get the local label.
    let mut pub_e = ev("9.9.9.9", "/usr/bin/curl");
    enrich(&mut pub_e, &source(), &mut FirstSeen::default(), "2026-10-08");
    assert_ne!(pub_e["destination"]["geo"]["city_name"], LOCAL_LABEL);
}

/// 3. The home location comes from the public IP only with permission;
///    otherwise the user picks a city and nothing leaves the machine.
#[test]
fn home_location_private() {
    // No permission, no choice: ask, do not look up.
    assert_eq!(
        home_location(None, false, Some("9.9.9.9"), &source()),
        Home::AskUser
    );
    // Permission withheld is not overridden by having an IP to hand.
    assert_eq!(home_location(Some(""), false, Some("9.9.9.9"), &source()), Home::AskUser);
    // The user's own choice wins and still performs no lookup.
    assert_eq!(
        home_location(Some("Tunis"), false, Some("9.9.9.9"), &source()),
        Home::Chosen("Tunis".into())
    );
    // A chosen city is not discarded just because the feed is allowed.
    assert_eq!(
        home_location(Some("Tunis"), true, Some("9.9.9.9"), &source()),
        Home::Chosen("Tunis".into())
    );
    // Allowed and nothing chosen: derive it.
    match home_location(None, true, Some("9.9.9.9"), &source()) {
        Home::Derived(g) => assert_eq!(g.city.as_deref(), Some("Frankfurt")),
        other => panic!("expected Derived, got {other:?}"),
    }
    // Allowed but no database to answer with: still ask rather than guess.
    assert_eq!(home_location(None, true, Some("9.9.9.9"), &NoGeo), Home::AskUser);
}

/// 4. Named lists of each kind; domains match by suffix on label boundaries.
#[test]
fn lookup_lists_fast() {
    let mut l = LookupService::default();
    l.update("tor", "ip", vec!["9.9.9.9".into(), "1.2.3.4".into()], false);
    l.update("bad", "domain", vec!["evil.com".into(), ".tracker.net".into()], false);
    l.update("corp", "cidr", vec!["10.8.0.0/24".into()], false);

    assert!(l.contains("tor", "9.9.9.9"));
    assert!(!l.contains("tor", "9.9.9.8"));

    assert!(l.contains("bad", "evil.com"), "the domain itself");
    assert!(l.contains("bad", "a.b.evil.com"), "a subdomain");
    assert!(l.contains("bad", "x.tracker.net"), "leading dot stripped on load");
    assert!(
        !l.contains("bad", "notevil.com"),
        "a suffix match must respect label boundaries"
    );
    assert!(!l.contains("bad", "evil.com.co"), "not a parent of the entry");

    assert!(l.contains("corp", "10.8.0.17"));
    assert!(!l.contains("corp", "10.9.0.17"));

    // A list nobody defined matches NOTHING. Matching everything would turn a
    // typo in a rule into a rule that fires on every event.
    assert!(!l.contains("typo", "9.9.9.9"));

    assert_eq!(l.names(), vec!["bad", "corp", "tor"]);

    // O(1) average: 50k entries must not be measurably slower than 2.
    l.update(
        "big",
        "ip",
        (0..50_000).map(|i| format!("198.51.{}.{}", i / 256, i % 256)).collect(),
        false,
    );
    let t = Instant::now();
    for _ in 0..10_000 {
        assert!(l.contains("big", "198.51.100.7"));
    }
    let per = t.elapsed() / 10_000;
    assert!(per.as_micros() < 20, "set lookup took {per:?} each");
}

/// 5. The four first-seen tags, once each, with 90-day decay.
#[test]
fn first_seen_tags() {
    let mut f = FirstSeen::default();
    let mut e = json!({
        "destination": {"ip": "9.9.9.9"},
        "process": {"executable": "/usr/bin/curl"},
        "dns": {"question": {"name": "example.com"}}
    });
    enrich(&mut e, &source(), &mut f, "2026-10-08");
    let tags: Vec<&str> = e["symbiot"]["tags"].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
    assert!(tags.contains(&"first_seen:process"), "{tags:?}");
    assert!(tags.contains(&"first_seen:destination_for_process"), "{tags:?}");
    assert!(tags.contains(&"first_seen:domain"), "{tags:?}");
    assert!(tags.contains(&"first_seen:country"), "{tags:?}");

    // The SECOND identical event is not first-seen anything. A tag that fires
    // every time carries no information at all.
    let mut again = json!({
        "destination": {"ip": "9.9.9.9"},
        "process": {"executable": "/usr/bin/curl"},
        "dns": {"question": {"name": "example.com"}}
    });
    enrich(&mut again, &source(), &mut f, "2026-10-08");
    assert!(again["symbiot"].get("tags").is_none(), "{again:?}");

    // A known process reaching a NEW destination is first-seen for that pair
    // only — that is the pairing the tag is named after.
    let mut pair = ev("8.8.4.4", "/usr/bin/curl");
    enrich(&mut pair, &source(), &mut f, "2026-10-08");
    let t2: Vec<&str> = pair["symbiot"]["tags"].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
    assert_eq!(t2, vec!["first_seen:destination_for_process"]);

    // Behaviour 5's persistence. An in-memory set makes every process on the
    // machine "first seen" again after a restart, so the tag that is
    // supposed to mean "this is new" would instead mean "symbiotd restarted".
    {
        use symbiotd::store::{self, EventStore};
        let dir = std::env::temp_dir()
            .join(format!("symbiotd-fs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let key = store::load_or_create_key(&dir.join("key")).expect("key");
        let st = EventStore::open(&dir.join("events.db"), &key).expect("store");
        let ms = st.module("pipeline.enrich");

        let mut a = FirstSeen::default();
        assert!(a.note("process", "/usr/bin/curl", "2026-10-13"));
        assert!(a.note("domain", "example.com", "2026-10-13"));
        assert!(a.note("country", "DE", "2026-10-13"));
        assert!(a.note("dest_for_process", "/usr/bin/curl\u{2}9.9.9.9", "2026-10-13"));
        assert!(a.dirty(), "something changed, so a save is due");
        a.save(&ms).expect("save");
        assert!(!a.dirty(), "and not due again until something changes");

        // A fresh instance — a restart — must NOT call these new again.
        let mut b = FirstSeen::load(&ms).expect("load");
        assert_eq!(b.len(), 4, "everything survived the restart");
        assert!(!b.note("process", "/usr/bin/curl", "2026-10-13"),
                "a process seen before the restart is not new after it");
        assert!(!b.note("domain", "example.com", "2026-10-13"));
        assert!(!b.note("country", "DE", "2026-10-13"));
        assert!(!b.note("dest_for_process", "/usr/bin/curl\u{2}9.9.9.9", "2026-10-13"));
        // And something genuinely new still IS new.
        assert!(b.note("process", "/usr/bin/wget", "2026-10-13"));

        // The KINDS stay apart across a save: a key under one kind must not
        // satisfy another, or a first-seen domain would silence a
        // first-seen process of the same name.
        let mut c = FirstSeen::default();
        assert!(c.note("process", "same-name", "2026-10-13"));
        c.save(&ms).expect("save");
        let mut d = FirstSeen::load(&ms).expect("load");
        assert!(!d.note("process", "same-name", "2026-10-13"));
        assert!(d.note("domain", "same-name", "2026-10-13"),
                "the same key under a different kind is still new");

        // A decay that emptied a kind must not resurrect it from disk.
        let mut e = FirstSeen::default();
        e.note("process", "/old", "2026-01-01");
        e.save(&ms).expect("save");
        assert_eq!(e.decay("2026-07-10"), 1);
        e.save(&ms).expect("save after decay");
        let f = FirstSeen::load(&ms).expect("load");
        assert_eq!(f.len(), 0, "the decayed key stayed gone");

        let _ = std::fs::remove_dir_all(&dir);
    }

    // Decay: entries older than the 90-day cutoff are forgotten, newer ones
    // kept, so a thing that returns after three months is new again.
    let mut d = FirstSeen::default();
    assert!(d.note("process", "/old", "2026-01-01"));
    assert!(d.note("process", "/new", "2026-10-01"));
    assert_eq!(d.decay("2026-07-10"), 1);
    assert_eq!(d.len(), 1);
    assert!(d.note("process", "/old", "2026-10-08"), "forgotten, so new again");
    assert!(!d.note("process", "/new", "2026-10-08"), "kept, so not new");
}

/// 6. Under 50 µs p99 per event.
#[test]
fn enrich_latency() {
    let g = source();
    let mut f = FirstSeen::default();
    let mut us: Vec<u128> = Vec::with_capacity(5_000);
    for i in 0..5_000u32 {
        let mut e = json!({
            "destination": {"ip": format!("9.9.9.9")},
            "process": {"executable": format!("/usr/bin/p{}", i % 50)},
            "dns": {"question": {"name": format!("h{}.example.com", i % 500)}}
        });
        let t = Instant::now();
        enrich(&mut e, &g, &mut f, "2026-10-08");
        us.push(t.elapsed().as_nanos() as u128);
    }
    us.sort_unstable();
    let p99 = us[us.len() * 99 / 100] as f64 / 1000.0;
    assert!(p99 < 50.0, "p99 was {p99:.1} µs");
}

/// 7. `lookups.update` replaces or appends atomically and records the actor.
#[test]
fn lookup_update_atomic() {
    let mut l = LookupService::default();
    l.update("bad", "domain", vec!["a.com".into(), "b.com".into()], false);
    assert_eq!(l.len("bad"), 2);

    // Append adds without dropping what was there.
    l.update("bad", "domain", vec!["c.com".into()], true);
    assert_eq!(l.len("bad"), 3);
    assert!(l.contains("bad", "a.com") && l.contains("bad", "c.com"));

    // Replace swaps the WHOLE list: the old entries stop matching in the same
    // step the new ones start. A half-applied replace would match neither set.
    l.update("bad", "domain", vec!["z.com".into()], false);
    assert_eq!(l.len("bad"), 1);
    assert!(!l.contains("bad", "a.com"), "replace must drop the old entries");
    assert!(l.contains("bad", "z.com"));

    // Duplicates in one update collapse, so a list cannot grow unboundedly
    // from a repeated feed.
    l.update("bad", "domain", vec!["z.com".into(), "z.com".into()], true);
    assert_eq!(l.len("bad"), 1);

    let a = lookups_update_audit("bad", "domain", 1, false, "user:ek", "2026-10-08T10:00:00Z");
    assert_eq!(a["actor"], "user:ek");
    assert_eq!(a["action"], "lookups.update");
    assert_eq!(a["list"], "bad");
    assert_eq!(a["mode"], "replace");
    assert_eq!(a["values"], 1);
    assert_eq!(
        lookups_update_audit("bad", "domain", 1, true, "user:ek", "x")["mode"],
        "append"
    );
}
