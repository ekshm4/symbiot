//! `redaction` behaviours 1 and 5 — the two increment 1 pulls
//! (`20-increments/inc-1-see/INCREMENT.md`: "redaction | 1, 5 | headers,
//! custom rules").
//!
//! Test names are the contract from `redaction/tech.md`: `header_redaction`
//! and `custom_rules`.
//!
//! Both assertions are written so they can FAIL. Header redaction is checked
//! against headers that must be masked AND against headers that must survive,
//! because a redactor that masks everything passes the first half and destroys
//! the event. Custom rules are checked for firing, for NOT firing when they do
//! not match, and for rejecting a bad pattern — a validator that accepts
//! everything would otherwise look identical to one that works.

use symbiotd::redact::{
    header_is_secret, redact_header, redact_headers, CustomRule, RuleError, Rules, MASK,
    SECRET_HEADERS,
};

/// Behaviour 1: "HTTP header fields named Authorization, Proxy-Authorization,
/// Cookie, Set-Cookie, X-Api-Key, X-Auth-Token (case-insensitive) have values
/// replaced by `••• redacted •••`."
#[test]
fn header_redaction() {
    // Every name the spec lists, in a casing it was NOT written in here — the
    // whole point of the case-insensitive rule is that the wire casing is the
    // client's choice, not ours.
    let cases: [(&str, &str); 6] = [
        ("authorization", "Bearer eyJhbGciOiJIUzI1NiJ9.e30.sig"),
        ("PROXY-AUTHORIZATION", "Basic dXNlcjpwYXNzd29yZA=="),
        ("Cookie", "session=9f2a1c7b4e; theme=dark"),
        ("set-cookie", "session=9f2a1c7b4e; HttpOnly; Secure"),
        ("x-api-key", "k-live-2f8c91ab44de"),
        ("X-AUTH-token", "t_8841aabbccdd0099"),
    ];
    assert_eq!(
        cases.len(),
        SECRET_HEADERS.len(),
        "the spec lists {} secret headers and this test exercises {} — if a name was \
         added to SECRET_HEADERS it must be exercised here too, or it is listed and \
         unproven",
        SECRET_HEADERS.len(),
        cases.len()
    );

    for (name, value) in cases {
        let (clean, found) = redact_header("http.request.headers", name, value);
        assert_eq!(
            clean, MASK,
            "header {name} must be replaced wholesale by the mask, got {clean:?}"
        );
        // The original value must be GONE, not merely partly covered. A
        // `Cookie` with three pairs where only one was masked still leaks two.
        assert!(
            !clean.contains(value),
            "header {name} still contains its original value"
        );
        for piece in value.split(|c: char| c == ' ' || c == ';' || c == '=') {
            if piece.len() >= 8 {
                assert!(
                    !clean.contains(piece),
                    "header {name}: the fragment {piece:?} survived redaction"
                );
            }
        }
        // Behaviour 4: the redaction is RECORDED, and the record names the
        // header. Six redacted headers that all say "http.request.headers"
        // tell the reader nothing about which one was withheld.
        assert_eq!(found.len(), 1, "header {name}: expected one record, got {found:?}");
        assert_eq!(found[0].reason, "secret_header");
        assert!(
            found[0].field.contains(name.trim()),
            "the record for {name} does not name it: {:?}",
            found[0].field
        );
        assert!(header_is_secret(name), "header_is_secret disagrees for {name}");
    }

    // The other half, and the one that makes this a check rather than a
    // ritual: a header that is NOT a credential must survive intact. A
    // redactor that masked every header would satisfy every assertion above.
    let kept: [(&str, &str); 4] = [
        ("Content-Type", "application/json; charset=utf-8"),
        ("User-Agent", "Mozilla/5.0 (X11; Linux x86_64)"),
        ("X-Request-Id", "7b3f9a2c-1d44-4e8b-9c01-aa3311ff0022"),
        ("Accept-Encoding", "gzip, deflate, br"),
    ];
    for (name, value) in kept {
        let (clean, found) = redact_header("http.request.headers", name, value);
        assert_eq!(
            clean, value,
            "header {name} is not a credential header and must survive unchanged"
        );
        assert!(
            found.is_empty(),
            "header {name} was recorded as redacted but nothing in it is secret: {found:?}"
        );
        assert!(!header_is_secret(name));
    }

    // A header that is innocent by name but whose value carries a real token
    // must still be scanned — otherwise a signed redirect URL in `Location`
    // walks straight into the store.
    let (clean, found) = redact_header(
        "http.response.headers",
        "Location",
        "https://example.test/cb?t=ghp_0123456789abcdefghij",
    );
    assert!(
        !clean.contains("ghp_0123456789abcdefghij"),
        "a GitHub token inside a non-credential header survived: {clean}"
    );
    assert!(
        found.iter().any(|r| r.reason == "github_token"),
        "the token in Location was masked but not recorded as a github_token: {found:?}"
    );

    // A whole header set keeps its order, because `Set-Cookie` repeats and a
    // consumer re-pairing names with values positionally would otherwise
    // attribute the wrong value to the wrong name.
    let set: Vec<(String, String)> = vec![
        ("Host".into(), "api.example.test".into()),
        ("Authorization".into(), "Bearer abc".into()),
        ("Set-Cookie".into(), "a=1".into()),
        ("Set-Cookie".into(), "b=2".into()),
        ("Accept".into(), "*/*".into()),
    ];
    let (out, found) = redact_headers("http.request.headers", &set);
    assert_eq!(out.len(), set.len());
    let names: Vec<&str> = out.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["Host", "Authorization", "Set-Cookie", "Set-Cookie", "Accept"]);
    assert_eq!(out[0].1, "api.example.test");
    assert_eq!(out[1].1, MASK);
    assert_eq!(out[2].1, MASK);
    assert_eq!(out[3].1, MASK);
    assert_eq!(out[4].1, "*/*");
    assert_eq!(
        found.len(),
        3,
        "three secret headers were present and {} were recorded: {found:?}",
        found.len()
    );
}

/// Behaviour 5: "Users can add custom regex rules via config; invalid regex is
/// rejected at config validation."
#[test]
fn custom_rules() {
    // --- a valid rule fires, and reports its own reason ------------------
    let rules = Rules::compile(&[CustomRule {
        name: "acme-internal-ticket".into(),
        // A shape the built-ins deliberately know nothing about: this is the
        // case custom rules exist for.
        regex: r"ACME-[0-9]{4}-[A-Z]{6}".into(),
        reason: "acme_ticket".into(),
    }])
    .expect("a valid pattern must compile");
    assert_eq!(rules.len(), 1);
    assert_eq!(rules.names(), ["acme-internal-ticket"]);

    let (clean, found) =
        rules.redact_str("process.args", "deploy --ticket ACME-7781-QWERTY --force");
    assert!(
        !clean.contains("ACME-7781-QWERTY"),
        "the custom rule did not remove its own match: {clean}"
    );
    assert!(clean.contains(MASK), "the match was removed but not masked: {clean}");
    assert!(
        clean.contains("--force"),
        "the custom rule swallowed text outside its match: {clean}"
    );
    assert!(
        found.iter().any(|r| r.reason == "acme_ticket"),
        "the redaction was not recorded with the rule's reason: {found:?}"
    );

    // --- and does NOT fire on text it does not match ---------------------
    // Without this, a rule that replaced everything would pass above.
    let (clean, found) = rules.redact_str("process.args", "deploy --ticket ACME-77-QWERTY");
    assert_eq!(
        clean, "deploy --ticket ACME-77-QWERTY",
        "the custom rule matched a string it should not have"
    );
    assert!(found.is_empty(), "a non-match was recorded as a redaction: {found:?}");

    // --- the built-ins still run alongside -------------------------------
    // Adding a custom rule must not replace the built-in set; a user who adds
    // one pattern and loses nine is worse off than before.
    let (clean, found) =
        rules.redact_str("process.args", "x AKIAIOSFODNN7EXAMPLE y ACME-0001-ABCDEF z");
    assert!(!clean.contains("AKIAIOSFODNN7EXAMPLE"), "built-in lost: {clean}");
    assert!(!clean.contains("ACME-0001-ABCDEF"), "custom lost: {clean}");
    assert!(found.iter().any(|r| r.reason == "aws_access_key_id"), "{found:?}");
    assert!(found.iter().any(|r| r.reason == "acme_ticket"), "{found:?}");

    // --- an empty rule set behaves exactly like the built-ins alone ------
    let none = Rules::default();
    assert!(none.is_empty());
    let (a, _) = none.redact_str("f", "x AKIAIOSFODNN7EXAMPLE y");
    let (b, _) = symbiotd::redact::redact_str("f", "x AKIAIOSFODNN7EXAMPLE y");
    assert_eq!(a, b, "an empty custom set changed the built-in result");

    // --- invalid regex is REJECTED, naming the rule ----------------------
    for bad in ["ACME-[0-9", "a{2,1}", "(?P<", "*"] {
        let err = Rules::compile(&[CustomRule {
            name: "broken".into(),
            regex: bad.into(),
            reason: "r".into(),
        }])
        .expect_err(&format!("the invalid pattern {bad:?} was accepted"));
        match &err {
            RuleError::BadRegex { name, message } => {
                assert_eq!(name, "broken");
                assert!(!message.is_empty(), "the rejection gave no reason");
            }
            other => panic!("expected BadRegex for {bad:?}, got {other:?}"),
        }
        // The message a user will actually read has to name the config key and
        // the rule, or they cannot find which of their 40 patterns is wrong.
        let text = err.to_string();
        assert!(text.contains("capture.redaction.custom_patterns"), "{text}");
        assert!(text.contains("broken"), "{text}");
        assert!(!text.contains('\n'), "the warning must be one line: {text:?}");
    }

    // One bad rule rejects the WHOLE set, rather than silently running with
    // the good ones: a user who mistyped a pattern must be told, not left
    // believing a protection is active when it is not.
    let err = Rules::compile(&[
        CustomRule { name: "good".into(), regex: "abc".into(), reason: "r".into() },
        CustomRule { name: "bad".into(), regex: "[".into(), reason: "r".into() },
    ])
    .expect_err("a set containing one bad rule was accepted");
    assert!(matches!(err, RuleError::BadRegex { .. }), "{err:?}");

    // --- the config limits the spec states -------------------------------
    let many: Vec<CustomRule> = (0..101)
        .map(|i| CustomRule {
            name: format!("r{i}"),
            regex: format!("tok{i}[0-9]+"),
            reason: "r".into(),
        })
        .collect();
    assert_eq!(
        Rules::compile(&many).err(),
        Some(RuleError::TooMany { count: 101 }),
        "the 100-rule config limit was not enforced"
    );
    // 100 exactly must be accepted, or the limit is off by one and a valid
    // config is refused.
    assert!(Rules::compile(&many[..100]).is_ok(), "exactly 100 rules was refused");

    // A nameless rule is refused, because the name is what the redaction
    // record reports and an anonymous match cannot be tuned by the user.
    assert_eq!(
        Rules::compile(&[CustomRule {
            name: "  ".into(),
            regex: "abc".into(),
            reason: "r".into()
        }])
        .err(),
        Some(RuleError::MissingName { index: 0 })
    );

    // A rule with no reason still reports something identifiable.
    let r = Rules::compile(&[CustomRule {
        name: "nameless-reason".into(),
        regex: "ZZZ[0-9]{3}".into(),
        reason: "".into(),
    }])
    .expect("a missing reason is not a validation error");
    let (_, found) = r.redact_str("f", "ZZZ123");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].reason, "custom:nameless-reason");
}
