//! `02-backend/01-agent-connections/agent-discovery-and-pairing` (6) and
//! `agent-client/confirm_restricted` (1).

use agent_client::pairing::*;
use std::path::Path;

/// 1. A local Agent is added automatically; denied access shows the group
///    fix.
#[test]
fn local_autodetect() {
    let sock = Path::new(LOCAL_SOCKET);

    let found = discover_local(sock, true, true);
    assert_eq!(found, LocalAgent::Found { socket: sock.to_path_buf() });
    // Added with no dialog: "this machine" is not something a user should
    // have to configure.
    assert!(found.auto_add());

    // Present but not accessible is the COMMON case on a fresh install, and
    // it is not an error state — it is a group the user has not joined.
    let denied = discover_local(sock, true, false);
    assert!(!denied.auto_add(), "it must not be added while unusable");
    match &denied {
        LocalAgent::PermissionDenied { socket, fix } => {
            assert_eq!(socket, sock);
            assert!(fix.contains("usermod -aG symbiot"), "{fix}");
            // The part people miss: group membership is read at login, so
            // without the re-login the fix looks like it did not work.
            assert!(fix.contains("log out"), "{fix}");
            assert!(fix.contains("only read at login"), "it says WHY: {fix}");
        }
        other => panic!("expected PermissionDenied, got {other:?}"),
    }

    // Neither state blocks the window opening.
    assert!(!found.blocks_startup());
    assert!(!denied.blocks_startup());

    assert_eq!(LOCAL_SOCKET, "/run/symbiot/symbiotd.sock");
}

/// 2. With no local Agent, onboarding shows how to install it and the App
///    still opens.
#[test]
fn no_local_agent() {
    let absent = discover_local(Path::new(LOCAL_SOCKET), false, false);
    match &absent {
        LocalAgent::Absent { install_hint } => {
            assert!(install_hint.contains("apt install"), "{install_hint}");
            assert!(install_hint.contains("docs/install.md"), "{install_hint}");
            // It reads as a next step, not a failure.
            assert!(!install_hint.to_lowercase().contains("error"), "{install_hint}");
        }
        other => panic!("expected Absent, got {other:?}"),
    }
    assert!(!absent.auto_add());
    // The claim: the App still opens. A user with no Agent needs the window
    // to read the instructions in.
    assert!(!absent.blocks_startup());

    // `accessible` is irrelevant when nothing is there, so a probe that
    // errors for the wrong reason still reports Absent.
    assert_eq!(discover_local(Path::new(LOCAL_SOCKET), false, true), absent);
}

/// 3. Add machine takes name, address[:port] and code.
#[test]
fn add_machine_flow() {
    let m = parse_add("server", "10.0.0.5:9000", "ABCD-1234").expect("parsed");
    assert_eq!(m.name, "server");
    assert_eq!(m.host, "10.0.0.5");
    assert_eq!(m.port, 9000);
    // The dashes and spaces people type from a printed code are stripped,
    // because rejecting "ABCD-1234" when the terminal printed it that way
    // is an error of ours, not theirs.
    assert_eq!(m.code, "ABCD1234");
    assert_eq!(parse_add("s", "h", "abcd 1234").expect("spaces").code, "abcd1234");

    // Host alone gets the default port.
    assert_eq!(parse_add("s", "10.0.0.5", "x1").expect("p").port, DEFAULT_PORT);
    assert_eq!(parse_add("s", "nas.local", "x1").expect("p").host, "nas.local");

    // IPv6 must be bracketed, because `::1:8787` is ambiguous and guessing
    // would connect somewhere the user did not mean.
    let v6 = parse_add("s", "[2001:db8::1]:9000", "x1").expect("v6");
    assert_eq!(v6.host, "2001:db8::1");
    assert_eq!(v6.port, 9000);
    let v6d = parse_add("s", "[2001:db8::1]", "x1").expect("v6 default");
    assert_eq!(v6d.port, DEFAULT_PORT);
    // Unbracketed v6 is treated as a host, not split on its last colon.
    assert_eq!(parse_add("s", "2001:db8::1", "x1").expect("bare v6").host, "2001:db8::1");
    // A bracket with no close is an error rather than a guess.
    assert!(parse_add("s", "[2001:db8::1", "x1").is_err());
    // And a bad port after a bracketed address is an error too — the
    // bracketed and unbracketed paths parse the port separately, so both
    // need the check. A mutation run found only one of them tested.
    let e = parse_add("s", "[2001:db8::1]:notaport", "x1").expect_err("bad v6 port");
    assert!(e.to_string().contains("not a port"), "{e}");

    // Each field is required, with a message saying what to do.
    for (n, a, c, expect) in [
        ("", "h", "x1", "name"),
        ("s", "", "x1", "address"),
        ("s", "h", "", "symbiot pair"),
    ] {
        let e = parse_add(n, a, c).expect_err("required");
        assert_eq!(e.code(), "INVALID_ARGS");
        assert!(e.to_string().contains(expect), "{e}");
    }
    // A port that is not a number says so rather than defaulting silently.
    let e = parse_add("s", "h:notaport", "x1").expect_err("bad port");
    assert!(e.to_string().contains("not a port"), "{e}");
    // A code with punctuation other than the separators is refused.
    assert!(parse_add("s", "h", "abc$123").is_err());
}

/// 4. The fingerprint's first 16 hex chars are shown and checked before
///    anything is saved.
#[test]
fn fingerprint_check_test() {
    let full = "A1B2C3D4E5F60718293A4B5C6D7E8F90A1B2C3D4E5F60718293A4B5C6D7E8F90";
    let short = fingerprint_short(full);

    // Sixteen hex characters, lowercased, grouped in fours so a human can
    // read them off a terminal without losing their place.
    assert_eq!(short, "a1b2 c3d4 e5f6 0718");
    assert_eq!(short.chars().filter(|c| c.is_ascii_hexdigit()).count(), FINGERPRINT_SHOWN);
    assert_eq!(FINGERPRINT_SHOWN, 16);

    // Colons and spaces in the input are ignored, since fingerprints are
    // printed both ways.
    assert_eq!(fingerprint_short("a1:b2:c3:d4:e5:f6:07:18:29"), short);

    let check = fingerprint_check(full);
    assert_eq!(check.show, short);
    assert!(check.prompt.contains("symbiot pair"), "{}", check.prompt);
    // It tells the user what to do if it does NOT match, which is the only
    // case that matters.
    assert!(check.prompt.contains("stop"), "{}", check.prompt);
    assert!(check.prompt.contains("something else answered"), "{}", check.prompt);

    // Nothing is saved while it is unconfirmed. The App has nothing to
    // compare a first fingerprint against, so this is a step the user takes
    // rather than a value the App checks for them.
    assert!(!check.confirmed);
    assert!(!may_save(&check), "an unconfirmed fingerprint must not be saved");

    let confirmed = FingerprintCheck { confirmed: true, ..check };
    assert!(may_save(&confirmed));

    // Two different fingerprints look different in the first 16 — otherwise
    // showing 16 would be pointless.
    let other = "9999999999999999A1B2C3D4E5F60718";
    assert_ne!(fingerprint_short(other), short);
}

/// 5. Wrong code, lockout, unreachable host and certificate mismatch each
///    have a plain error with a next step.
#[test]
fn pairing_errors() {
    // Wrong code counts down, so the user knows a lockout is coming.
    let e = attempt_result(1, 300);
    assert_eq!(e, PairError::WrongCode { attempts_left: 4 });
    assert!(e.to_string().contains("4 attempts left"), "{e}");
    assert_eq!(e.code(), "WRONG_CODE");
    // Singular reads correctly on the last one.
    assert!(attempt_result(4, 300).to_string().contains("1 attempt left"),
            "{}", attempt_result(4, 300));

    // Then it locks.
    let locked = attempt_result(MAX_CODE_ATTEMPTS, 300);
    assert_eq!(locked, PairError::LockedOut { seconds: 300 });
    assert_eq!(locked.code(), "RATE_LIMITED");
    assert!(locked.to_string().contains("300 seconds"), "{locked}");
    assert_eq!(MAX_CODE_ATTEMPTS, 5);

    let unreachable = PairError::Unreachable { host: "10.0.0.5".into() };
    assert!(unreachable.to_string().contains("10.0.0.5"), "{unreachable}");

    let mismatch = PairError::CertificateMismatch {
        expected: "a1b2 c3d4".into(),
        got: "9999 8888".into(),
    };
    // It names BOTH, so the user can tell a reinstall from an impostor.
    assert!(mismatch.to_string().contains("a1b2 c3d4"), "{mismatch}");
    assert!(mismatch.to_string().contains("9999 8888"), "{mismatch}");

    // Every error has a next step, and they are all different — an error
    // with no next step leaves the user guessing which of several things
    // went wrong.
    let all = [
        PairError::WrongCode { attempts_left: 2 },
        PairError::LockedOut { seconds: 300 },
        PairError::Unreachable { host: "h".into() },
        PairError::CertificateMismatch { expected: "a".into(), got: "b".into() },
        PairError::InvalidForm("x".into()),
    ];
    let mut steps: Vec<&str> = all.iter().map(|e| e.next_step()).collect();
    let n = steps.len();
    steps.sort();
    steps.dedup();
    assert_eq!(steps.len(), n, "two errors share a next step");
    for e in &all {
        assert!(!e.next_step().is_empty(), "{e:?}");
        assert!(e.next_step().len() > 20, "{e:?}: {}", e.next_step());
    }

    // The mismatch step says DO NOT CONTINUE, because that is the one error
    // where carrying on is the dangerous choice.
    let m = &all[3];
    assert!(m.next_step().contains("Do not continue"), "{}", m.next_step());

    // Each code is distinct, so a caller can branch on them.
    let mut codes: Vec<&str> = all.iter().map(|e| e.code()).collect();
    let n = codes.len();
    codes.sort();
    codes.dedup();
    assert_eq!(codes.len(), n);
}

/// 6. Removing a machine deletes its keys from the keyring and its entry
///    from `agents.toml`.
#[test]
fn remove_machine_test() {
    let toml = "\
# machines this App knows about
[[agents]]
id = \"aaa\"
name = \"laptop\"
host = \"10.0.0.5\"
port = 8787

[[agents]]
id = \"bbb\"
name = \"server\"
host = \"10.0.0.6\"
port = 8787

[ui]
theme = \"dark\"
";

    let (removal, rest) = remove_machine("aaa", toml);

    // BOTH halves, always. Leaving the key means a removed machine can still
    // be authenticated to; leaving the entry means the App keeps trying to
    // reach something the user removed.
    assert_eq!(removal.agent_id, "aaa");
    assert!(removal.config_entry_removed);
    assert_eq!(removal.keyring_refs.len(), 2);
    assert!(removal.keyring_refs.iter().any(|r| r.contains("client-key")), "{:?}",
            removal.keyring_refs);
    assert!(removal.keyring_refs.iter().any(|r| r.contains("client-cert")), "{:?}",
            removal.keyring_refs);
    for r in &removal.keyring_refs {
        assert!(r.contains("aaa"), "the refs name the right agent: {r}");
        assert!(!r.contains("bbb"), "{r}");
    }

    // The removed entry is gone.
    assert!(!rest.contains("\"aaa\""), "{rest}");
    assert!(!rest.contains("laptop"), "{rest}");
    // The OTHER machine survives untouched, which is the thing a naive
    // rewrite gets wrong.
    assert!(rest.contains("\"bbb\""), "{rest}");
    assert!(rest.contains("server"), "{rest}");
    assert!(rest.contains("10.0.0.6"), "{rest}");
    // And so does everything this code does not understand — a comment and
    // an unrelated section. Rewriting the whole file would lose them.
    assert!(rest.contains("# machines this App knows about"), "{rest}");
    assert!(rest.contains("[ui]"), "{rest}");
    assert!(rest.contains("theme = \"dark\""), "{rest}");
    // Exactly one `[[agents]]` block is left.
    assert_eq!(rest.matches("[[agents]]").count(), 1, "{rest}");

    // Removing the LAST agent block must not swallow the section after it.
    // This is the case the skip-until-next-section check exists for: with
    // `aaa` removed the loop stops skipping at the next `[[agents]]`, but
    // with `bbb` removed the next thing is `[ui]`, and without the check
    // everything from there on is dropped.
    let (last, rest_last) = remove_machine("bbb", toml);
    assert!(last.config_entry_removed);
    assert!(!rest_last.contains("\"bbb\""), "{rest_last}");
    assert!(rest_last.contains("\"aaa\""), "the earlier agent survives: {rest_last}");
    assert!(rest_last.contains("[ui]"),
            "the section AFTER the removed block survives: {rest_last}");
    assert!(rest_last.contains("theme = \"dark\""), "{rest_last}");
    assert_eq!(rest_last.matches("[[agents]]").count(), 1, "{rest_last}");

    // Removing one that is not there reports that nothing was removed,
    // rather than claiming success.
    let (nothing, same) = remove_machine("zzz", toml);
    assert!(!nothing.config_entry_removed);
    assert_eq!(same.matches("[[agents]]").count(), 2);

    // The entry written on pairing is the one removal looks for, so the two
    // halves agree.
    let m = parse_add("laptop", "10.0.0.5", "x1").expect("parsed");
    let entry = agents_toml_entry(&m, "ccc", "a1b2c3d4");
    assert!(entry.contains("id = \"ccc\""), "{entry}");
    assert!(entry.contains("fingerprint = \"a1b2c3d4\""), "{entry}");
    // The key REFERENCE is stored, never a key.
    assert!(entry.contains("client_key_ref"), "{entry}");
    assert!(!entry.contains("BEGIN"), "no key material in the config: {entry}");
    let (r2, left) = remove_machine("ccc", &format!("{toml}\n{entry}"));
    assert!(r2.config_entry_removed, "a freshly written entry can be removed");
    assert!(!left.contains("\"ccc\""), "{left}");
}

/// agent-client 3: `confirm` always sends actor `human`.
#[test]
fn confirm_restricted() {
    assert_eq!(confirm_actor(), "human");

    let p = confirm_payload("plan-1", Some("s2"));
    assert_eq!(p["actor"], "human");
    assert_eq!(p["plan"], "plan-1");
    assert_eq!(p["step"], "s2");

    // The actor is not a parameter: there is no argument that makes a
    // confirmation come from anything else, which is what "always" means.
    let bulk = confirm_payload("plan-1", None);
    assert_eq!(bulk["actor"], "human");
    assert!(bulk["step"].is_null());

    // And it is the only actor this crate will ever send for a confirm,
    // asserted on the source so a second code path cannot appear quietly.
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/pairing.rs"))
        .expect("source");
    assert_eq!(src.matches("fn confirm_actor").count(), 1);
    for other in ["\"operator\"", "\"copilot\"", "\"coding_agent\"", "\"rule\""] {
        assert!(!src.contains(other), "{other} appears in the confirm path");
    }
}
