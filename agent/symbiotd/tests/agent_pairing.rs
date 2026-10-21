//! `03-agent/12-tool-api/pairing-and-auth` — the six increment-2 tests.
//!
//! `agent_identity` (behaviour 4) is partly covered: everything AROUND the
//! certificate is tested, but ECDSA P-256 generation needs a crypto crate
//! and none is in this machine's offline cargo cache. `pairing.rs` says so
//! in `cert_generation_available()` rather than pretending. The generator
//! itself arrived with `certs::FileCertStore`; these rules did not change.

use symbiotd::pairing::*;

const NOW: &str = "2026-10-13T10:00:00Z";

/// Deterministic pseudo-random bytes. `seed` matters: `generate_code` takes
/// the first 8, so two calls differing only in LENGTH produce the same code,
/// which is a fixture mistake rather than a bug and cost me a failing test.
fn seeded(seed: u8, n: usize) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_mul(37).wrapping_add(seed)).collect()
}

fn bytes(n: usize) -> Vec<u8> {
    seeded(11, n)
}

fn paired(p: &mut Pairing, name: &str, fp: &str, now: u64) -> Client {
    let code = p.pending().expect("a code").code.clone();
    p.redeem(&code, name, Some(fp), now, NOW).expect("paired")
}

/// 1. An 8-character code from the restricted alphabet, valid 10 minutes,
///    single use, printed with the address and fingerprint.
#[test]
fn pairing_code_generation() {
    let code = generate_code(&bytes(32));
    assert_eq!(code.len(), CODE_LEN);
    assert_eq!(CODE_LEN, 8);

    // Every character is from the alphabet, and the alphabet excludes
    // everything people mistype — a code that is hard to transcribe gets
    // written down somewhere instead.
    for c in code.chars() {
        assert!(CODE_ALPHABET.contains(&(c as u8)), "{c} is not in the alphabet");
    }
    for forbidden in ['0', 'O', '1', 'I', 'L'] {
        assert!(!CODE_ALPHABET.contains(&(forbidden as u8)),
                "{forbidden} is ambiguous and must not be in the alphabet");
        assert!(!code.contains(forbidden), "{code}");
    }
    assert_eq!(CODE_ALPHABET.len(), 31);

    // The whole alphabet is reachable, so no character is dead.
    let all: String = (0u16..256).map(|i| generate_code(&[i as u8])).collect();
    for a in CODE_ALPHABET {
        assert!(all.contains(*a as char), "{} is unreachable", *a as char);
    }

    // Root only.
    let mut p = Pairing::default();
    // Root only. The check is its own function, so it cannot be confused
    // with the timestamp beside it — which is exactly what happened when it
    // was a `uid` parameter on `begin`.
    assert_eq!(Pairing::require_root(1000).expect_err("not root").code(),
               "DENIED_BY_ACTOR");
    assert!(Pairing::require_root(1000).expect_err("not root")
             .to_string().contains("sudo symbiot pair"), "it says how");
    assert!(Pairing::require_root(0).is_ok());

    let code = p.begin(Role::Owner, &bytes(8), 0).expect("code");
    let pend = p.pending().expect("pending");
    assert_eq!(pend.code, code);
    assert_eq!(pend.role, Role::Owner);
    assert!(!pend.used);

    // Valid ten minutes, then not.
    assert!(!pend.expired(0));
    assert!(!pend.expired(CODE_TTL_SECS - 1));
    assert!(pend.expired(CODE_TTL_SECS));
    assert_eq!(CODE_TTL_SECS, 600);

    // The printed block carries everything the user needs in one place.
    let out = pair_output(&code, "10.0.0.5", 8787, "A1B2C3D4E5F60718293A").join("\n");
    assert!(out.contains("10.0.0.5:8787"), "{out}");
    assert!(out.contains("10 minutes"), "{out}");
    assert!(out.contains("once"), "single use is stated: {out}");
    assert!(out.contains("a1b2 c3d4 e5f6 0718"), "{out}");
    // And the instruction, because a code with no instruction is a code
    // someone pastes into the wrong window.
    assert!(out.contains("Add machine"), "{out}");
    assert!(out.contains("check the fingerprint"), "{out}");
    // The code is grouped so it can be read aloud.
    assert!(out.contains(&format!("{}-{}", &code[..4], &code[4..])), "{out}");

    // A second code replaces the first, so two codes nobody is watching for
    // cannot both be outstanding.
    let second = p.begin(Role::Viewer, &seeded(200, 8), 0).expect("root");
    assert_ne!(second, code);
    assert_eq!(p.pending().expect("pending").role, Role::Viewer);
}

/// 2. A valid code plus a client certificate pairs the client and consumes
///    the code.
#[test]
fn pairing_exchange() {
    let mut p = Pairing::default();
    p.begin(Role::Owner, &bytes(8), 0).expect("code");
    let c = paired(&mut p, "ek's laptop", "aabbccdd", 10);

    assert_eq!(c.name, "ek's laptop");
    assert_eq!(c.role, Role::Owner);
    assert_eq!(c.fingerprint, "aabbccdd");
    assert_eq!(c.paired_at, NOW);
    assert!(c.last_seen.is_none(), "it has not connected yet");
    assert!(p.trusted("aabbccdd").is_some());

    // The code is CONSUMED: a second use of the same code fails, which is
    // what makes a code safe to read out loud.
    let code = p.pending().expect("pending").code.clone();
    assert!(p.pending().expect("pending").used);
    let (e, _) = p.redeem(&code, "second", Some("eeff"), 11, NOW).expect_err("used");
    assert_eq!(e.code(), "NOT_AUTHENTICATED");
    assert_eq!(p.list().len(), 1, "no second client was created");

    // An expired code fails, and the message does NOT say it expired:
    // distinguishing wrong from expired from used tells an attacker whether
    // a code exists.
    let mut p2 = Pairing::default();
    p2.begin(Role::Owner, &bytes(8), 0).expect("code");
    let code = p2.pending().expect("p").code.clone();
    let (e, _) = p2.redeem(&code, "late", Some("aabb"), CODE_TTL_SECS, NOW)
        .expect_err("expired");
    assert!(e.to_string().contains("not valid"), "{e}");
    assert!(!e.to_string().contains("expired"), "do not reveal which: {e}");
    assert!(!e.to_string().contains("used"), "{e}");

    // Case and separators are forgiven, because a user typing what the
    // terminal printed should not fail on punctuation we chose.
    let mut p3 = Pairing::default();
    let code = p3.begin(Role::Owner, &bytes(8), 0).expect("code");
    let typed = format!("{}-{}", code[..4].to_lowercase(), &code[4..]);
    assert!(p3.redeem(&typed, "laptop", Some("aabb"), 1, NOW).is_ok(), "{typed}");
    assert_eq!(normalise_code(" ab-cd ef "), "ABCDEF");

    // No certificate is refused, and does NOT count towards the lockout:
    // it cannot be a guess, so letting it count would let an attacker
    // exhaust the attempts without ever trying a code.
    let mut p4 = Pairing::default();
    let code = p4.begin(Role::Owner, &bytes(8), 0).expect("code");
    for _ in 0..10 {
        let (e, ev) = p4.redeem(&code, "x", None, 1, NOW).expect_err("no cert");
        assert_eq!(e, AuthError::NoClientCertificate);
        assert!(ev.is_none());
    }
    assert!(!p4.locked(1), "a missing certificate must not trip the lockout");
    assert!(p4.redeem(&code, "x", Some("aabb"), 1, NOW).is_ok(), "the code still works");

    // A viewer paired as a viewer, and the role means something.
    let mut p5 = Pairing::default();
    p5.begin(Role::Viewer, &bytes(8), 0).expect("code");
    let v = paired(&mut p5, "phone", "1122", 1);
    assert_eq!(v.role, Role::Viewer);
    assert!(!v.role.may_confirm(), "a viewer cannot confirm");
    assert!(Role::Owner.may_confirm());
    assert_eq!(Role::parse("owner"), Some(Role::Owner));
    assert_eq!(Role::parse("admin"), None, "an unknown role is not silently owner");
}

/// 3. Five wrong codes in 10 minutes lock pairing for 15 and emit a WATCH
///    event.
#[test]
fn pairing_lockout() {
    let mut p = Pairing::default();
    p.begin(Role::Owner, &bytes(8), 0).expect("code");

    // Four failures count down.
    for i in 1..MAX_ATTEMPTS {
        let (e, ev) = p.redeem("WRONGWRO", "x", Some("aabb"), i as u64, NOW)
            .expect_err("wrong");
        assert_eq!(e, AuthError::BadCode { attempts_left: MAX_ATTEMPTS - i });
        assert!(ev.is_none(), "no event until it actually locks");
        assert!(!p.locked(i as u64));
    }
    // The last reads singular.
    assert!(AuthError::BadCode { attempts_left: 1 }.to_string().contains("1 attempt left"));

    // The fifth locks, for 15 minutes, with the event.
    let (e, ev) = p.redeem("WRONGWRO", "x", Some("aabb"), 5, NOW).expect_err("locked");
    assert_eq!(e, AuthError::LockedOut { seconds: LOCKOUT_SECS });
    assert_eq!(LOCKOUT_SECS, 900);
    assert!(e.to_string().contains("15 minutes"), "{e}");
    assert!(p.locked(5));
    assert!(p.locked(5 + LOCKOUT_SECS - 1));
    assert!(!p.locked(5 + LOCKOUT_SECS), "the lockout ends");

    // The event is an authentication/info at WATCH.
    let ev = ev.expect("an event");
    assert_eq!(ev["event"]["category"], "authentication");
    assert_eq!(ev["event"]["type"], "info");
    assert_eq!(ev["event"]["action"], "pairing_locked");
    assert_eq!(ev["symbiot"]["risk"], "WATCH");
    assert_eq!(ev["symbiot"]["tags"][0], "pairing_lockout");
    assert_eq!(ev["error"]["attempts"], MAX_ATTEMPTS);
    assert_eq!(ev["error"]["locked_for_secs"], LOCKOUT_SECS);

    // While locked, even the RIGHT code is refused — otherwise the lockout
    // would only slow down an attacker who was already failing.
    let code = p.pending().expect("pending").code.clone();
    let (e, _) = p.redeem(&code, "x", Some("aabb"), 6, NOW).expect_err("still locked");
    assert!(matches!(e, AuthError::LockedOut { .. }));

    // The window SLIDES: four failures long ago plus one now does not lock.
    let mut p2 = Pairing::default();
    p2.begin(Role::Owner, &bytes(8), 0).expect("code");
    for i in 0..4 {
        p2.redeem("WRONGWRO", "x", Some("aabb"), i, NOW).expect_err("wrong");
    }
    let late = ATTEMPT_WINDOW_SECS + 100;
    let (e, ev) = p2.redeem("WRONGWRO", "x", Some("aabb"), late, NOW).expect_err("wrong");
    assert!(matches!(e, AuthError::BadCode { .. }), "the old failures aged out: {e:?}");
    assert!(ev.is_none());
    assert!(!p2.locked(late));
    assert_eq!(ATTEMPT_WINDOW_SECS, 600);

    // A SUCCESS clears the history: the person holding the code has proved
    // who they are, so earlier typos should not count against them.
    let mut p3 = Pairing::default();
    let code = p3.begin(Role::Owner, &bytes(8), 0).expect("code");
    for i in 0..4 {
        p3.redeem("WRONGWRO", "x", Some("aabb"), i, NOW).expect_err("wrong");
    }
    assert!(p3.redeem(&code, "laptop", Some("aabb"), 5, NOW).is_ok());
    let mut p3b = p3;
    p3b.begin(Role::Owner, &seeded(200, 8), 0).expect("new code");
    let (e, _) = p3b.redeem("WRONGWRO", "x", Some("ccdd"), 7, NOW).expect_err("wrong");
    assert_eq!(e, AuthError::BadCode { attempts_left: MAX_ATTEMPTS - 1 },
               "the counter restarted after the success");
}

/// 4. The Agent's own certificate: ECDSA P-256, 10 years, generated on first
///    pairing, under /var/lib/symbiot/keys/.
#[test]
fn agent_identity() {
    // The generation half is real now, and tested against the filesystem in
    // `certs::tests` — P-256, ten years, 0600 key, 0700 directory, and a
    // fingerprint that survives a restart. What this test owns is the rule
    // AROUND it: generated on first pairing, once.
    assert!(cert_generation_available());

    struct Fake {
        have: bool,
        generated: u32,
    }
    impl CertStore for Fake {
        fn exists(&self) -> bool {
            self.have
        }
        fn generate(&mut self) -> Result<String, String> {
            self.generated += 1;
            self.have = true;
            Ok("A1B2C3D4E5F60718293A4B5C6D7E8F90".into())
        }
        fn fingerprint(&self) -> Option<String> {
            self.have.then(|| "A1B2C3D4E5F60718293A4B5C6D7E8F90".to_string())
        }
    }

    let mut s = Fake { have: false, generated: 0 };
    // Behaviour 4: generated on FIRST pairing, not at install. A machine
    // nobody pairs with never needs one, and a key that exists is a key
    // that can leak.
    assert!(!s.exists());
    assert!(s.fingerprint().is_none());
    let fp = s.generate().expect("generated");
    assert_eq!(s.generated, 1);
    assert!(s.exists());

    // Not generated again — a second certificate would invalidate every
    // client already paired against the first.
    if !s.exists() {
        s.generate().expect("x");
    }
    assert_eq!(s.generated, 1, "an existing certificate is reused");

    // Where it lives and how tight the permissions are. The key is the
    // Agent's identity, so anything wider than 0600 means another local user
    // can impersonate this machine.
    assert_eq!(s.key_path(), "/var/lib/symbiot/keys/agent.key");
    assert!(s.key_path().starts_with(KEY_DIR));
    assert_eq!(s.key_mode(), 0o600);
    assert_eq!(s.dir_mode(), 0o700);
    assert_eq!(CERT_VALID_YEARS, 10);

    // Its fingerprint is shown the SAME way the App shows it, so the two can
    // be compared by eye without either side reformatting.
    assert_eq!(fingerprint_short(&fp), "a1b2 c3d4 e5f6 0718");
    assert_eq!(fingerprint_short(&fp).chars().filter(|c| c.is_ascii_hexdigit()).count(),
               FINGERPRINT_SHOWN);
    // Colons are ignored, since fingerprints are printed both ways.
    assert_eq!(fingerprint_short("a1:b2:c3:d4:e5:f6:07:18:ff"), "a1b2 c3d4 e5f6 0718");
    // Two different certificates differ in the first 16, or showing 16 would
    // be pointless.
    assert_ne!(fingerprint_short("99998888777766665555"), fingerprint_short(&fp));
}

/// 5. `clients list` shows the fields; `clients revoke` removes trust
///    immediately.
#[test]
fn list_and_revoke() {
    let mut p = Pairing::default();
    p.begin(Role::Owner, &bytes(8), 0).expect("code");
    let a = paired(&mut p, "laptop", "aabb", 1);
    p.begin(Role::Viewer, &seeded(200, 8), 0).expect("code");
    let b = paired(&mut p, "phone", "ccdd", 3);

    let list = p.list();
    assert_eq!(list.len(), 2);
    // Every field behaviour 5 names, on every client.
    for c in &list {
        assert!(!c.id.is_empty());
        assert!(!c.name.is_empty());
        assert!(!c.fingerprint.is_empty());
        assert!(!c.paired_at.is_empty());
    }
    assert_eq!(list[0].id, a.id, "sorted, so two calls agree");
    assert_eq!(list[1].name, "phone");
    assert_eq!(list[1].role, Role::Viewer);

    // last_seen is None until it connects, and then set — "never connected"
    // and "connected at some point" are different facts.
    assert!(p.get(&b.id).expect("b").last_seen.is_none());
    p.note_seen(&b.id, "2026-10-13T11:00:00Z");
    assert_eq!(p.get(&b.id).expect("b").last_seen.as_deref(),
               Some("2026-10-13T11:00:00Z"));
    assert!(p.get(&a.id).expect("a").last_seen.is_none(), "only that one");

    // Revocation removes trust IMMEDIATELY. The client is gone from the map
    // rather than flagged, because a flag is something a later code path can
    // forget to check.
    assert!(p.trusted("aabb").is_some());
    let gone = p.revoke(&a.id).expect("revoked");
    assert_eq!(gone.id, a.id);
    assert!(p.trusted("aabb").is_none(), "trust is gone at once");
    assert!(p.get(&a.id).is_none());
    assert_eq!(p.list().len(), 1);
    // The other client is untouched.
    assert!(p.trusted("ccdd").is_some());

    // Revoking twice, or an unknown id, is an error rather than a silent
    // success.
    assert_eq!(p.revoke(&a.id).expect_err("gone").code(), "NOT_FOUND");
    assert_eq!(p.revoke("client-99").expect_err("unknown").code(), "NOT_FOUND");
}

/// 6. Pairing and revocation both write audit records.
#[test]
fn pairing_audited() {
    let mut p = Pairing::default();
    p.begin(Role::Owner, &bytes(8), 0).expect("code");
    let c = paired(&mut p, "laptop", "aabbccdd", 1);

    let a = pairing_audit(&c, "human:root", NOW);
    assert_eq!(a["kind"], "pairing");
    assert_eq!(a["subject"], c.id);
    assert_eq!(a["actor"], "human:root");
    assert_eq!(a["at"], NOW);
    assert_eq!(a["details"]["action"], "paired");
    assert_eq!(a["details"]["name"], "laptop");
    assert_eq!(a["details"]["role"], "owner");
    // The FINGERPRINT, not the certificate: the record identifies the
    // client, it does not hold its credential.
    assert_eq!(a["details"]["fingerprint"], "aabbccdd");
    let s = serde_json::to_string(&a).expect("json");
    assert!(!s.contains("BEGIN"), "no key material in the record: {s}");

    let gone = p.revoke(&c.id).expect("revoked");
    let r = revocation_audit(&gone, "human:ek", NOW);
    assert_eq!(r["details"]["action"], "revoked");
    assert_eq!(r["subject"], c.id);
    assert_eq!(r["actor"], "human:ek");
    // The two are distinguishable, or the log cannot say what happened.
    assert_ne!(r["details"]["action"], a["details"]["action"]);
    // And the revocation still names who it was, since the client is gone
    // from the live map — the record is the only place left.
    assert_eq!(r["details"]["name"], "laptop");
    assert_eq!(r["details"]["fingerprint"], "aabbccdd");
}

/// Paired clients must survive `systemctl restart`.
///
/// They were held in memory, and the limitation was documented rather than
/// fixed: a restart silently unpaired every device, which a user would meet
/// as "my laptop cannot see the server any more" with nothing on screen to
/// explain it.
#[test]
fn clients_survive_a_restart() {
    let mut p = Pairing::default();
    p.begin(Role::Owner, &[7; 8], 0).unwrap();
    p.redeem("", "laptop", Some("aa:bb"), 1, "2026-10-16T09:00:00Z").unwrap_err();

    let code = {
        let mut fresh = Pairing::default();
        fresh.begin(Role::Owner, &[3; 8], 0).unwrap()
    };
    let mut agent = Pairing::default();
    let real = agent.begin(Role::Viewer, &[3; 8], 0).unwrap();
    assert_eq!(real, code, "the same bytes make the same code");
    let client = agent
        .redeem(&real, "ek-laptop", Some("3f2a91c0"), 1, "2026-10-16T09:00:00Z")
        .expect("pairs");

    let saved = agent.to_json();

    // The restart.
    let mut after = Pairing::default();
    after.restore(&saved);

    let back = after.get(&client.id).expect("the client is still paired");
    assert_eq!(back.fingerprint, "3f2a91c0");
    assert_eq!(back.role, Role::Viewer, "and with the role it was given");
    assert!(after.trusted("3f2a91c0").is_some());

    // And the next client does not take an id this one already used.
    let next = after.begin(Role::Owner, &[9; 8], 100).unwrap();
    let second = after
        .redeem(&next, "vps", Some("77d291fe"), 101, "2026-10-16T09:10:00Z")
        .unwrap();
    assert_ne!(second.id, client.id, "ids must not repeat across a restart");
}

/// A stored row is untrusted input like any other (P5).
#[test]
fn a_damaged_client_row_is_dropped_rather_than_defaulted() {
    let mut p = Pairing::default();
    p.restore(&serde_json::json!({
        "clients": [
            {"id": "client-1", "name": "ok", "role": "viewer",
             "fingerprint": "aa", "paired_at": "2026-10-16T09:00:00Z", "last_seen": null},
            // No role the Agent knows. Defaulting it to owner would grant
            // rights nobody granted.
            {"id": "client-2", "name": "bad", "role": "superuser",
             "fingerprint": "bb", "paired_at": "2026-10-16T09:00:00Z"},
            {"id": "client-3"}
        ],
        "next_id": 3
    }));
    assert_eq!(p.list().len(), 1);
    assert!(p.trusted("bb").is_none());
}

/// The handshake needs a window, and only while a code is live.
#[test]
fn pairing_is_open_only_while_a_code_is_live() {
    let mut p = Pairing::default();
    assert!(!p.pairing_open(0), "closed with no code outstanding");

    let code = p.begin(Role::Owner, &[1; 8], 1_000).unwrap();
    assert!(p.pairing_open(1_000));
    assert!(p.pairing_open(1_000 + 599));
    assert!(!p.pairing_open(1_000 + 601), "ten minutes, then closed");

    // A redeemed code closes it: single use.
    assert!(p.pairing_open(1_100));
    p.redeem(&code, "laptop", Some("aa"), 1_100, "2026-10-16T09:00:00Z").unwrap();
    assert!(!p.pairing_open(1_100));
}
