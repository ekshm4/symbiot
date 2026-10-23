//! `03-agent/01-runtime/config-system`, the increment-1 behaviours: 2, 4, 5, 6, 7.

use serde_json::json;
use symbiotd::config::{
    apply_section, mask_secrets, write_atomic, AuditRecord, SetOutcome,
};

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("symbiotd-cfg1-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

// ----------------------------------------- 2. invalid_module_section_isolated

#[test]
fn invalid_module_section_isolated() {
    let d = tmpdir("modules");
    let p = d.join("symbiotd.toml");
    std::fs::write(
        &p,
        r#"
[modules.net_watch]
threshold = 5

[modules.file_watch]
threshold = "not a number"

[modules.no_schema]
anything = true
"#,
    )
    .unwrap();
    let mut cfg = symbiotd::config::load(Some(&p)).expect("load");
    assert_eq!(cfg.modules.len(), 3, "every table is kept: {:?}", cfg.modules);

    cfg.validate_modules(|id| match id {
        "net_watch" | "file_watch" => Some(json!({
            "type": "object",
            "properties": {"threshold": {"type": "integer"}},
        })),
        // A module declaring NO configuration is not a module whose
        // configuration is wrong.
        _ => None,
    });

    let bad = cfg.disabled_modules();
    assert_eq!(bad.len(), 1, "only the invalid one is disabled: {bad:?}");
    assert_eq!(bad[0].0, "file_watch");
    assert!(bad[0].1.contains("threshold"), "the message must name the field: {}", bad[0].1);

    // The valid neighbour and the schema-less one are untouched. The point of
    // behaviour 2 is that one mistyped option cannot stop the Agent.
    let ok: Vec<&str> = cfg.modules.iter().filter(|m| m.error.is_none()).map(|m| m.id.as_str()).collect();
    assert!(ok.contains(&"net_watch") && ok.contains(&"no_schema"), "{ok:?}");

    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------------------------------------- 4. atomic_write

/// What this does NOT cover: the `fsync`.
///
/// Deleting `sync_all` from `write_atomic` leaves every assertion here green,
/// because durability is only observable across a power loss — the rename
/// still succeeds and the contents are still correct in the page cache. So
/// this tests ATOMICITY (the rename, no leftover temp file, the previous file
/// surviving a failed write) and not durability. Do not read a green run as
/// evidence the fsync is there; read `write_atomic` for that, where the
/// comment says why it cannot be dropped.
#[test]
fn atomic_write() {
    let d = tmpdir("atomic");
    let p = d.join("symbiotd.toml");
    std::fs::write(&p, "[capture]\nburst = 1\n").unwrap();

    write_atomic(&p, "[capture]\nburst = 2\n").expect("write");
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "[capture]\nburst = 2\n");

    // No temp file is left behind: a leftover `.symbiotd.toml.tmpNNN` beside
    // the real config is the kind of thing an operator edits by mistake.
    let leftovers: Vec<String> = std::fs::read_dir(&d)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains("tmp"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");

    // The temp file is in the SAME directory, because rename is only atomic
    // within one filesystem. Proven by writing where /tmp could not help: a
    // read-only directory cannot be renamed INTO from elsewhere either, so
    // instead assert the previous content survives a failed write.
    let ro = d.join("sub");
    std::fs::create_dir_all(&ro).unwrap();
    let target = ro.join("c.toml");
    write_atomic(&target, "first").expect("write");
    let mut perms = std::fs::metadata(&ro).unwrap().permissions();
    use std::os::unix::fs::PermissionsExt;
    perms.set_mode(0o500); // no write
    std::fs::set_permissions(&ro, perms).unwrap();
    let failed = write_atomic(&target, "second");
    assert!(failed.is_err(), "a write into a read-only directory must fail");
    let mut perms = std::fs::metadata(&ro).unwrap().permissions();
    perms.set_mode(0o700);
    std::fs::set_permissions(&ro, perms).unwrap();
    // Behaviour 4's promise: the PREVIOUS file is intact.
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "first");

    let _ = std::fs::remove_dir_all(&d);
}

// -------------------------------------------------- 5. reconfigure_or_restart

#[test]
fn reconfigure_or_restart() {
    let d = tmpdir("reconf");
    let p = d.join("symbiotd.toml");
    let schema = json!({"type": "object", "properties": {}});
    let before = json!({"burst": 1});
    let after = json!({"burst": 2});

    // Accepted: watchers see the new value and nothing restarts.
    let seen = std::cell::RefCell::new(Vec::<(String, serde_json::Value)>::new());
    let (outcome, _a) = apply_section(
        &p, "capture", &before, &after, &schema, "[capture]\nburst = 2\n", "ek",
        |_v| Ok(()),
        |s, v| seen.borrow_mut().push((s.to_string(), v.clone())),
    )
    .expect("apply");
    assert_eq!(outcome, SetOutcome::Reconfigured);
    assert_eq!(seen.borrow().len(), 1, "the watcher must be notified");
    assert_eq!(seen.borrow()[0].0, "capture");
    assert_eq!(seen.borrow()[0].1, after);

    // Refused: the change is KEPT on disk and the module restarts. Reverting
    // it silently would leave the file and the running state disagreeing with
    // no way for anyone to tell which is live.
    let (outcome, _a) = apply_section(
        &p, "capture", &before, &after, &schema, "[capture]\nburst = 3\n", "ek",
        |_v| Err("cannot resize the ring while attached".into()),
        |_s, _v| {},
    )
    .expect("apply");
    match outcome {
        SetOutcome::Restarted { reason } => {
            assert!(reason.contains("cannot resize"), "{reason}");
        }
        other => panic!("expected a restart, got {other:?}"),
    }
    assert_eq!(
        std::fs::read_to_string(&p).unwrap(),
        "[capture]\nburst = 3\n",
        "a refused reconfigure must NOT revert the file"
    );

    let _ = std::fs::remove_dir_all(&d);
}

// -------------------------------------------------- 6. config_change_audited

#[test]
fn config_change_audited() {
    let d = tmpdir("audit");
    let p = d.join("symbiotd.toml");
    let schema = json!({
        "type": "object",
        "properties": {
            "endpoint": {"type": "string"},
            "api_key": {"type": "string", "format": "secret"},
        },
    });
    let before = json!({"endpoint": "https://a", "api_key": "OLD-SECRET-VALUE"});
    let after = json!({"endpoint": "https://b", "api_key": "NEW-SECRET-VALUE"});

    let (_o, audit) = apply_section(
        &p, "cloud", &before, &after, &schema, "x = 1\n", "ek",
        |_v| Ok(()), |_s, _v| {},
    )
    .expect("apply");

    assert_eq!(
        audit,
        AuditRecord {
            actor: "ek".into(),
            section: "cloud".into(),
            before: json!({"endpoint": "https://a", "api_key": "<set>"}),
            after: json!({"endpoint": "https://b", "api_key": "<set>"}),
        }
    );

    // The thing that matters: NEITHER secret is in the record. An audit log
    // holding the secret it recorded the change of is a worse leak than the
    // change, because it is kept deliberately and for longer.
    let text = format!("{audit:?}");
    assert!(!text.contains("OLD-SECRET-VALUE"), "{text}");
    assert!(!text.contains("NEW-SECRET-VALUE"), "{text}");
    // And the non-secret change IS recorded, or the log is useless.
    assert!(text.contains("https://a") && text.contains("https://b"), "{text}");

    let _ = std::fs::remove_dir_all(&d);
}

// ---------------------------------------------- 7. config_get_masks_secrets

#[test]
fn config_get_masks_secrets() {
    let schema = json!({
        "type": "object",
        "properties": {
            "url": {"type": "string"},
            "token": {"type": "string", "format": "secret"},
            "legacy": {"type": "string", "x-secret": true},
            "never_set": {"type": "string", "format": "secret"},
        },
    });
    let values = json!({"url": "https://x", "token": "tok_live_abc", "legacy": "p@ss"});
    let masked = mask_secrets(&values, &schema);

    assert_eq!(masked["token"], "<set>");
    assert_eq!(masked["legacy"], "<set>", "x-secret must mask too");
    assert_eq!(masked["url"], "https://x", "a non-secret field is unchanged");

    // ABSENT stays absent. "<set>" for a field nobody configured would tell an
    // operator a secret exists when none does.
    assert!(masked.get("never_set").is_none(), "{masked}");

    // The value itself never appears anywhere in the output.
    let text = masked.to_string();
    assert!(!text.contains("tok_live_abc"), "{text}");
    assert!(!text.contains("p@ss"), "{text}");

    // A schema with no properties leaves the values alone rather than
    // emptying them.
    assert_eq!(mask_secrets(&values, &json!({"type": "object"})), values);
}
