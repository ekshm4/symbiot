//! `03-agent/08-response-modules/response` — the eight increment-2 tests.
//!
//! This is the only code in Symbiot that changes a machine, and almost every
//! test is a refusal: the dangerous mistakes are specific and foreseeable.

use symbiotd::response::*;

const NOW: &str = "2026-10-13T10:00:00Z";

fn env() -> Environment {
    Environment {
        resolvers: vec!["192.168.1.1".into(), "1.1.1.1".into()],
        gateways: vec!["192.168.1.254".into()],
        paired_apps: vec!["192.168.1.50".into()],
        symbiotd_pid: 900,
        admins: vec!["ek".into(), "ops".into()],
        kernel_threads: vec![2, 3, 4],
    }
}

/// 1. `block_ip` adds to the nftables set, with a timeout when asked, and
///    returns its undo.
#[test]
fn block_ip_with_undo() {
    let o = block_ip("203.0.113.9", "out", None, &env(), false).expect("blocked");
    assert!(o.would.contains("203.0.113.9"), "{}", o.would);
    assert!(o.would.contains("until it is unblocked"), "{}", o.would);
    assert_eq!(o.changes[0]["set"], BLOCK_SET);
    assert_eq!(o.changes[0]["element"], "203.0.113.9");
    assert_eq!(o.changes[0]["direction"], "out");
    assert!(o.reversible);

    // The undo is part of the RESULT, not something the caller works out.
    let undo = o.undo.clone().expect("an undo");
    assert_eq!(undo["tool"], "response.unblock_ip");
    assert_eq!(undo["args"]["ip"], "203.0.113.9");
    assert_eq!(undo["args"]["direction"], "out", "the undo matches what was done");

    // A duration becomes an nftables timeout, and the plain text says how
    // long — "blocked" without a duration reads as permanent.
    let t = block_ip("203.0.113.9", "both", Some(3_600), &env(), false).expect("blocked");
    assert!(t.would.contains("3600 seconds"), "{}", t.would);
    assert!(t.changes[0]["command"].as_str().expect("cmd").contains("timeout 3600s"),
            "{}", t.changes[0]["command"]);

    // A CIDR range works, since behaviour 1 says `ip|cidr`.
    let c = block_ip("203.0.113.0/24", "out", None, &env(), false).expect("blocked");
    assert_eq!(c.changes[0]["element"], "203.0.113.0/24");

    // The direction is checked rather than passed through: a typo would
    // produce a rule that blocks nothing.
    for bad in ["outbound", "", "IN", "sideways"] {
        let e = block_ip("203.0.113.9", bad, None, &env(), false).expect_err(bad);
        assert_eq!(e.code(), "INVALID_ARGS");
        assert!(e.to_string().contains("in, out or both"), "{e}");
    }
    for ok in ["in", "out", "both"] {
        assert!(block_ip("203.0.113.9", ok, None, &env(), false).is_ok(), "{ok}");
    }

    // Something that is not an address at all.
    assert_eq!(block_ip("not-an-address", "out", None, &env(), false)
                   .expect_err("bad").code(), "INVALID_ARGS");

    // And the undo itself works, with no further undo offered — unblocking
    // again is a decision for a human, not an automatic reversal.
    let u = unblock_ip("203.0.113.9", "out", false).expect("unblocked");
    assert!(u.would.contains("unblock"), "{}", u.would);
    assert!(u.undo.is_none());
}

/// 2. Blocking loopback, the resolver, the gateway or a paired App is
///    refused with CONFLICT and a plain reason.
#[test]
fn block_safety_guard() {
    let e = env();
    let cases = [
        ("127.0.0.1", "itself"),
        ("::1", "itself"),
        ("192.168.1.1", "DNS resolver"),
        ("1.1.1.1", "DNS resolver"),
        ("192.168.1.254", "gateway"),
        ("192.168.1.50", "Symbiot App"),
    ];
    for (addr, expect) in cases {
        let r = block_ip(addr, "out", None, &e, false).expect_err(addr);
        assert_eq!(r.code(), "CONFLICT", "{addr}");
        let msg = r.to_string();
        assert!(msg.contains(expect), "{addr}: {msg}");
        // The reason says what would HAPPEN, not which rule fired. A refusal
        // that only says CONFLICT leaves the operator retrying.
        assert!(
            msg.contains("would") || msg.contains("breaks") || msg.contains("lock you out"),
            "{addr}: {msg}"
        );
    }

    // The paired-App reason is the one worth spelling out: it would lock the
    // owner out of the thing they would use to undo it.
    let msg = block_ip("192.168.1.50", "out", None, &e, false).expect_err("app").to_string();
    assert!(msg.contains("undo this"), "{msg}");

    // An address that is none of those IS blocked, so the guard is not
    // refusing everything.
    assert!(block_ip("203.0.113.9", "out", None, &e, false).is_ok());
    assert!(block_ip("8.8.8.8", "out", None, &e, false).is_ok(),
            "a resolver this machine does not use is fine");

    // A CIDR whose address is protected is refused too — writing
    // 192.168.1.1/32 must not be a way round the rule.
    assert_eq!(block_ip("192.168.1.1/32", "out", None, &e, false)
                   .expect_err("cidr").code(), "CONFLICT");

    // With an empty environment nothing is protected except loopback, which
    // is a property of the address rather than of the configuration.
    let bare = Environment::default();
    assert!(block_ip("192.168.1.1", "out", None, &bare, false).is_ok());
    assert_eq!(block_ip("127.0.0.1", "out", None, &bare, false)
                   .expect_err("loopback").code(), "CONFLICT");

    // The guard is exported, so other tools use the same one rather than
    // their own copy.
    assert!(block_guard("203.0.113.9", &e).is_ok());
    assert!(block_guard("127.0.0.1", &e).is_err());
}

/// 3. `block_domain` blocks the current addresses, tagged, and re-resolves.
#[test]
fn block_domain_test() {
    let e = env();
    let ips = vec!["203.0.113.9".to_string(), "203.0.113.10".to_string()];
    let o = block_domain("evil.test", &ips, &e, false).expect("blocked");

    assert_eq!(o.changes.len(), 2, "one element per address");
    for c in &o.changes {
        // The TAG carries the domain: nftables holds addresses, but the user
        // asked about a name, and an unblock would otherwise have to guess
        // which addresses belonged to it.
        assert_eq!(c["tag"], "domain:evil.test");
        assert_eq!(c["set"], BLOCK_SET);
    }
    assert!(o.would.contains("evil.test"), "{}", o.would);
    assert!(o.would.contains("2 addresses"), "{}", o.would);
    // The re-resolve interval is stated, because a user needs to know the
    // block follows the name rather than being a one-off.
    assert!(o.would.contains("10 minutes"), "{}", o.would);
    assert_eq!(DOMAIN_RERESOLVE_SECS, 600);
    assert_eq!(o.undo.clone().expect("undo")["args"]["domain"], "evil.test");

    // Singular reads correctly for one address.
    let one = block_domain("evil.test", &ips[..1], &e, false).expect("blocked");
    assert!(one.would.contains("1 address right now"), "{}", one.would);

    // A domain that resolves to nothing is refused with a reason rather than
    // silently blocking nothing.
    let r = block_domain("evil.test", &[], &e, false).expect_err("no addresses");
    assert_eq!(r.code(), "CONFLICT");
    assert!(r.to_string().contains("nothing"), "{r}");

    // Every resolved address is guarded individually: a domain that resolves
    // to the gateway must not be a way round behaviour 2.
    let sneaky = vec!["203.0.113.9".to_string(), "192.168.1.254".to_string()];
    let r = block_domain("evil.test", &sneaky, &e, false).expect_err("gateway");
    assert_eq!(r.code(), "CONFLICT");
    assert!(r.to_string().contains("192.168.1.254"), "it names the address: {r}");
    assert!(r.to_string().contains("gateway"), "{r}");
    assert!(r.to_string().contains("evil.test"), "and the domain asked for: {r}");

    // Not a domain at all.
    for bad in ["", "   ", "notadomain"] {
        assert_eq!(block_domain(bad, &ips, &e, false).expect_err(bad).code(),
                   "INVALID_ARGS");
    }
}

/// 4. stop (SIGTERM, write) and kill (SIGKILL, destructive); both refuse
///    PID 1, symbiotd and kernel threads.
#[test]
fn stop_kill_process_guarded() {
    let e = env();

    let s = stop_process(4242, &e, false).expect("stop");
    assert_eq!(s.changes[0]["signal"], "SIGTERM");
    assert!(s.would.contains("ask"), "SIGTERM asks: {}", s.would);
    // Neither is reversible, and neither offers an undo: restarting a
    // process is a different program with a different pid, so an undo would
    // promise something untrue.
    assert!(!s.reversible);
    assert!(s.undo.is_none());

    let k = kill_process(4242, &e, false).expect("kill");
    assert_eq!(k.changes[0]["signal"], "SIGKILL");
    assert!(k.would.contains("immediately"), "{}", k.would);
    assert!(k.would.contains("unsaved"), "it warns what is lost: {}", k.would);
    assert!(!k.reversible);

    // SIGTERM and SIGKILL read differently, because a confirm dialog should
    // say which one it is.
    assert_ne!(s.would, k.would);
    assert_eq!(tool_facts("response.stop_process").expect("f").1, "write");
    assert_eq!(tool_facts("response.kill_process").expect("f").1, "destructive");

    // Both refuse the same three things, with reasons.
    for (pid, expect) in [(1u32, "init"), (900, "Symbiot itself"), (2, "kernel thread")] {
        for (name, r) in [
            ("stop", stop_process(pid, &e, false)),
            ("kill", kill_process(pid, &e, false)),
        ] {
            let r = r.expect_err(&format!("{name} {pid}"));
            assert_eq!(r.code(), "CONFLICT", "{name} {pid}");
            assert!(r.to_string().contains(expect), "{name} {pid}: {r}");
        }
    }
    // PID 1's reason says what would happen.
    assert!(stop_process(1, &e, false).expect_err("init").to_string()
                .contains("shuts the machine down"));
    // Symbiot's reason says why it matters, not just that it is refused.
    assert!(stop_process(900, &e, false).expect_err("self").to_string()
                .contains("recording what happens next"));

    // 0 is not a pid.
    assert_eq!(stop_process(0, &e, false).expect_err("zero").code(), "INVALID_ARGS");

    // An ordinary pid is allowed, so the guard is not refusing everything.
    assert!(stop_process(12345, &e, false).is_ok());
    assert!(process_guard(12345, &e).is_ok());
}

/// 5. `lock_user` locks and expires the account, ends sessions only if
///    asked, and refuses root or the last admin.
#[test]
fn lock_user_guarded() {
    let e = env();
    let prev = "ek:$6$previoushash:19000:0:99999:7:::";

    let o = lock_user("ek", false, &e, prev, false).expect("locked");
    assert_eq!(o.changes[0]["op"], "shadow_edit");
    assert_eq!(o.changes[0]["set"]["password"], "locked");
    assert_eq!(o.changes[0]["set"]["expires"], 1);
    // The backup is in the change, so the undo has something to restore.
    assert_eq!(o.changes[0]["backup"], prev);
    assert_eq!(o.changes.len(), 1, "sessions are not ended unless asked");
    assert!(o.reversible);

    // The undo carries the PREVIOUS fields, so unlocking restores what was
    // there rather than guessing a default.
    let undo = o.undo.clone().expect("undo");
    assert_eq!(undo["tool"], "response.unlock_user");
    assert_eq!(undo["args"]["restore"], prev);

    // Sessions only when asked: logging someone out of unsaved work is a
    // separate decision from locking the account.
    let with = lock_user("ek", true, &e, prev, false).expect("locked");
    assert_eq!(with.changes.len(), 2);
    assert_eq!(with.changes[1]["op"], "end_sessions");
    assert!(with.would.contains("log out"), "{}", with.would);
    assert!(!o.would.contains("log out"), "{}", o.would);

    // root is refused.
    let r = lock_user("root", false, &e, prev, false).expect_err("root");
    assert_eq!(r.code(), "CONFLICT");
    assert!(r.to_string().contains("unrecoverable"), "{r}");

    // The LAST admin is refused; one of several is fine, which is the
    // distinction that makes the rule useful rather than blanket.
    let only = Environment { admins: vec!["ek".into()], ..env() };
    let r = lock_user("ek", false, &only, prev, false).expect_err("last admin");
    assert_eq!(r.code(), "CONFLICT");
    assert!(r.to_string().contains("only administrator"), "{r}");
    assert!(r.to_string().contains("lock you out"), "{r}");
    // With two admins, locking one works.
    assert!(lock_user("ek", false, &e, prev, false).is_ok());
    // And a NON-admin is never caught by that rule.
    assert!(lock_user("nobody", false, &only, prev, false).is_ok());

    assert_eq!(lock_user("", false, &e, prev, false).expect_err("empty").code(),
               "INVALID_ARGS");
}

/// 6. `remove_file` moves to quarantine and never deletes.
#[test]
fn remove_file_reversible() {
    let q = "/var/lib/symbiot/quarantine";
    let o = remove_file("/tmp/evil.sh", q, "abc123", NOW, false).expect("moved");

    assert_eq!(o.changes[0]["op"], "quarantine_move");
    assert_eq!(o.changes[0]["from"], "/tmp/evil.sh");
    assert_eq!(o.changes[0]["to"], format!("{q}/abc123"));
    // The metadata records where it came from, so the undo can put it back
    // and a reviewer can tell what it was.
    assert_eq!(o.changes[0]["metadata"]["original_path"], "/tmp/evil.sh");
    assert_eq!(o.changes[0]["metadata"]["sha256"], "abc123");
    assert_eq!(o.changes[0]["metadata"]["at"], NOW);

    // The wording says MOVED and says it can be put back. A user who
    // believes a file is gone will not come looking for it — and the file is
    // usually the evidence the alert was about.
    assert!(o.would.contains("move"), "{}", o.would);
    assert!(o.would.contains("not deleted"), "{}", o.would);
    assert!(o.would.contains("put back"), "{}", o.would);
    assert!(!o.would.contains("delete "), "{}", o.would);
    assert!(o.reversible);

    // There is no delete operation at all in what it would do.
    for c in &o.changes {
        assert_ne!(c["op"], "delete");
        assert_ne!(c["op"], "unlink");
    }

    let undo = o.undo.clone().expect("undo");
    assert_eq!(undo["tool"], "response.restore_file");
    assert_eq!(undo["args"]["path"], "/tmp/evil.sh");
    assert_eq!(undo["args"]["from"], format!("{q}/abc123"));

    // Symbiot's own storage and the quarantine store itself are refused:
    // moving them would lose the record.
    for p in ["/var/lib/symbiot", "/var/lib/symbiot/events.db", q,
              "/var/lib/symbiot/quarantine/abc123"] {
        let r = remove_file(p, q, "x", NOW, false).expect_err(p);
        assert_eq!(r.code(), "CONFLICT", "{p}");
        assert!(r.to_string().contains("lose the record"), "{p}: {r}");
    }

    // A relative path is refused rather than resolved against an unknown
    // working directory.
    for p in ["evil.sh", "", "./evil.sh"] {
        assert_eq!(remove_file(p, q, "x", NOW, false).expect_err(p).code(),
                   "INVALID_ARGS");
    }

    // It is a WRITE, not destructive, and reversible — which is the whole
    // reason it is a move.
    let (_, effect, reversible) = tool_facts("response.remove_file").expect("facts");
    assert_eq!(effect, "write");
    assert!(reversible);
}

/// 7. `restart_service` restarts a unit; `symbiotd.service` is refused.
#[test]
fn restart_service_test() {
    let o = restart_service("nginx.service", false).expect("restarted");
    assert_eq!(o.changes[0]["op"], "systemctl");
    assert_eq!(o.changes[0]["action"], "restart");
    assert_eq!(o.changes[0]["unit"], "nginx.service");
    assert!(o.would.contains("nginx"), "{}", o.would);
    // A restart cannot be undone: the service is already back up, and
    // "stop it again" is not what was asked for.
    assert!(!o.reversible);
    assert!(o.undo.is_none());

    // The bare name works too.
    assert!(restart_service("nginx", false).is_ok());

    // symbiotd is refused however it is spelled — a guard that can be
    // stepped round by spelling is not a guard.
    for spelling in ["symbiotd", "symbiotd.service", " symbiotd.service "] {
        let r = restart_service(spelling, false).expect_err(spelling);
        assert_eq!(r.code(), "CONFLICT", "{spelling}");
        assert!(r.to_string().contains("kill the plan"), "{spelling}: {r}");
        // And it says what to do instead rather than only refusing.
        assert!(r.to_string().contains("systemctl"), "{spelling}: {r}");
    }

    // A unit whose name merely contains it is NOT refused, or the guard
    // would block unrelated services.
    assert!(restart_service("symbiotd-helper.service", false).is_ok());

    assert_eq!(restart_service("", false).expect_err("empty").code(), "INVALID_ARGS");
}

/// 8. Every tool supports dry run and reports exactly what would change.
#[test]
fn dry_run_all() {
    let e = env();
    let q = "/var/lib/symbiot/quarantine";
    let prev = "ek:x:1:0:99999:7:::";
    let ips = vec!["203.0.113.9".to_string()];

    // The SAME function produces the outcome either way, so a dry run cannot
    // report something different from what the real call would do. That is
    // the structural claim; the pairs below assert it.
    let pairs: Vec<(&str, Outcome, Outcome)> = vec![
        ("block_ip",
         block_ip("203.0.113.9", "out", None, &e, true).expect("d"),
         block_ip("203.0.113.9", "out", None, &e, false).expect("w")),
        ("unblock_ip",
         unblock_ip("203.0.113.9", "out", true).expect("d"),
         unblock_ip("203.0.113.9", "out", false).expect("w")),
        ("block_domain",
         block_domain("evil.test", &ips, &e, true).expect("d"),
         block_domain("evil.test", &ips, &e, false).expect("w")),
        ("stop_process",
         stop_process(4242, &e, true).expect("d"),
         stop_process(4242, &e, false).expect("w")),
        ("kill_process",
         kill_process(4242, &e, true).expect("d"),
         kill_process(4242, &e, false).expect("w")),
        ("lock_user",
         lock_user("ek", false, &e, prev, true).expect("d"),
         lock_user("ek", false, &e, prev, false).expect("w")),
        ("remove_file",
         remove_file("/tmp/x", q, "abc", NOW, true).expect("d"),
         remove_file("/tmp/x", q, "abc", NOW, false).expect("w")),
        ("restart_service",
         restart_service("nginx", true).expect("d"),
         restart_service("nginx", false).expect("w")),
    ];

    for (name, dry, wet) in &pairs {
        assert!(dry.dry_run, "{name} did not record that it was a dry run");
        assert!(!wet.dry_run, "{name}");
        // Everything else is identical: the description, the changes and the
        // undo. A preview that differs from the real thing is not a preview.
        assert_eq!(dry.would, wet.would, "{name}: the description differs");
        assert_eq!(dry.changes, wet.changes, "{name}: the changes differ");
        assert_eq!(dry.undo, wet.undo, "{name}: the undo differs");
        assert_eq!(dry.reversible, wet.reversible, "{name}");
        // And it actually says something, rather than reporting an empty
        // preview.
        assert!(!dry.would.is_empty(), "{name}");
        assert!(!dry.changes.is_empty(), "{name}");
        assert_eq!(dry.to_json()["dry_run"], true, "{name}");
    }
    assert_eq!(pairs.len(), 8, "every tool in the module");

    // And every one is declared as supporting dry run, so the executor does
    // not mark any of them not-previewable.
    for tool in ["response.block_ip", "response.unblock_ip", "response.block_domain",
                 "response.stop_process", "response.kill_process", "response.lock_user",
                 "response.remove_file", "response.restart_service"] {
        assert!(supports_dry_run(tool), "{tool}");
        assert!(tool_facts(tool).is_some(), "{tool} has no facts");
    }
    // A tool this module does not serve is not claimed.
    assert!(!supports_dry_run("response.invented"));
    assert!(tool_facts("response.invented").is_none());

    // A dry run is still REFUSED by the guards: previewing something that
    // would be refused must not report that it would work.
    assert!(block_ip("127.0.0.1", "out", None, &e, true).is_err());
    assert!(stop_process(1, &e, true).is_err());
    assert!(restart_service("symbiotd", true).is_err());
    assert!(lock_user("root", false, &e, prev, true).is_err());
}

#[test]
fn ranges_cannot_hide_a_protected_address_and_invalid_ranges_never_become_commands(){
 for range in ["192.168.1.0/24","192.168.0.0/16","1.0.0.0/8","126.0.0.0/7","0.0.0.0/0","::/0","::/127","::ffff:127.0.0.1"]{
  assert_eq!(block_ip(range,"out",None,&env(),false).unwrap_err().code(),"CONFLICT","{range}");
 }
 let ipv6=Environment{gateways:vec!["2001:db8:1::ff".into()],paired_apps:vec!["2001:db8:2::9".into()],..Environment::default()};
 for range in ["2001:db8:1::/64","2001:db8:2::/64"]{assert_eq!(block_guard(range,&ipv6).unwrap_err().code(),"CONFLICT");}
 for bad in ["anything/24","203.0.113.1/33","::1/129","203.0.113.1/","203.0.113.1/24/1","203.0.113.1/-1","203.0.113.1/24;id","203.0.113.1\n","; id /24"]{
  assert_eq!(block_ip(bad,"out",None,&env(),false).unwrap_err().code(),"INVALID_ARGS","{bad}");
  assert_eq!(unblock_ip(bad,"out",false).unwrap_err().code(),"INVALID_ARGS","{bad}");
 }
 let canonical=block_ip("203.0.113.199/24","both",Some(60),&env(),false).unwrap();
 assert_eq!(canonical.changes[0]["element"],"203.0.113.0/24");assert_eq!(canonical.undo.unwrap()["args"]["ip"],"203.0.113.0/24");
 assert!(unblock_ip("203.0.113.9","sideways",false).is_err());
 for duration in [0,u64::MAX]{assert!(block_ip("203.0.113.9","both",Some(duration),&env(),false).is_err());}
}
#[test]
fn gpt_agent_protects_its_own_service_and_data(){
 for service in ["symbiot-gpt-agent","symbiot-gpt-agent.service"," symbiot-gpt-agent.service "]{assert_eq!(restart_service(service,false).unwrap_err().code(),"CONFLICT");}
 for path in ["/var/lib/symbiot-gpt","/var/lib/symbiot-gpt/events.db"]{assert_eq!(remove_file(path,"/var/lib/symbiot-gpt/quarantine","x",NOW,false).unwrap_err().code(),"CONFLICT");}
 assert!(restart_service("symbiot-gpt-agent-helper.service",false).is_ok());
}
