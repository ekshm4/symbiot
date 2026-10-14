//! The last four increment-1 tests in this crate: `export_descriptors`
//! (tool-registry 4), `actor_declaration` (local-socket-server 6) and
//! `sighup_reload` (process-and-privileges 6).
//!
//! `capability_drop` (process-and-privileges 3) is NOT here and is not
//! missing: runtime.rs says why — dropping capabilities requires running
//! privileged in the first place, so it is enforced by the systemd unit's
//! `CapabilityBoundingSet`, which `packaging/test-packaging.py` already
//! asserts is exactly the ten-capability keep-set with CAP_NET_RAW absent.
//! A second assertion here would test a Rust function that does not exist.

use serde_json::json;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_symbiotd")
}

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("symbiotd-r1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

// ------------------------------------- tool-registry 4: export_descriptors

#[test]
fn export_descriptors() {
    let d = tmpdir("export");
    // From the REPO ROOT: `load_descriptors` reads `tools/fixtures/tools`
    // relative to the working directory, so `--export-tools` only finds
    // anything where that path resolves. Worth knowing — run it anywhere else
    // and it writes an empty directory and exits 0.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("repo root");
    let out = Command::new(bin())
        .args(["--export-tools", d.to_str().unwrap()])
        .current_dir(root)
        .output()
        .expect("run");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));

    let files: Vec<String> = std::fs::read_dir(&d)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(!files.is_empty(), "nothing was written");
    // ONE FILE PER TOOL, named after the tool. The fixtures this refreshes are
    // matched by filename, so a single combined file would silently stop
    // refreshing them.
    assert!(files.iter().all(|f| f.ends_with(".json")), "{files:?}");

    // Each file is the descriptor, parseable and self-describing. A file whose
    // `name` did not match its filename would refresh the wrong fixture.
    for f in &files {
        let text = std::fs::read_to_string(d.join(f)).unwrap();
        let v: serde_json::Value = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("{f} is not valid JSON: {e}"));
        assert_eq!(
            v["name"].as_str().unwrap_or(""),
            f.trim_end_matches(".json"),
            "{f} describes a different tool"
        );
    }

    // And it really exported the registry rather than an empty directory it
    // created: the fixtures carry at least the four increment-0 tools.
    assert!(files.len() >= 4, "only exported {}: {files:?}", files.len());
    let _ = std::fs::remove_dir_all(&d);
}

// ------------------------------- local-socket-server 6: actor_declaration

#[test]
fn actor_declaration() {
    use symbiotd::toolapi::LOCAL_ACTORS;
    // The four a LOCAL client may claim. The list is the contract: a client
    // declaring anything else is refused DENIED_BY_ACTOR, which is what stops
    // a local tool from acting as a remote operator.
    assert_eq!(LOCAL_ACTORS, ["human", "copilot", "operator", "coding_agent"]);

    // The refusal is exercised over a real socket in socket_server.rs's
    // dispatch tests; here the thing worth pinning is that the set does not
    // quietly grow. An actor added without a decision would widen what a
    // local process may claim to be.
    assert!(!LOCAL_ACTORS.contains(&"remote_operator"));
    assert!(!LOCAL_ACTORS.contains(&"system"));
    assert_eq!(LOCAL_ACTORS.len(), 4);
}

// --------------------------- process-and-privileges 6: sighup_reload

#[test]
fn sighup_reload() {
    // A real signal to a real process. The reload CANNOT happen in the signal
    // handler — parsing TOML there deadlocks on an allocator lock the
    // interrupted thread may hold — so what this proves is that the flag the
    // handler sets is actually acted on.
    let d = tmpdir("sighup");
    let cfg = d.join("symbiotd.toml");
    std::fs::write(&cfg, "[capture]\nrate_limit_eps = 1234\n").unwrap();

    let mut child = Command::new(bin())
        .args(["--dev", "--config", cfg.to_str().unwrap()])
        .env("SYMBIOT_DEV_DIR", d.to_str().unwrap())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");

    // Wait for the socket, so the signal cannot arrive before the handler is
    // installed — a flaky test that passes on a fast machine is worse than no
    // test, because it only fails on someone else's.
    let sock = d.join("symbiotd.sock");
    for _ in 0..200 {
        if sock.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(sock.exists(), "the Agent never started");

    std::fs::write(&cfg, "[capture]\nrate_limit_eps = 4321\n").unwrap();
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    assert_eq!(unsafe { kill(child.id() as i32, 1) }, 0, "SIGHUP failed");

    // The reload runs on the pipeline loop's next turn — but "the next turn"
    // is not 800 ms when the rest of the suite is running beside it. This
    // waited a fixed 800 ms and failed the moment the box got busy, which is
    // the classic fixed-sleep timing test: it passes alone and fails in CI,
    // and the failure says nothing about the product.
    //
    // A longer window only costs time when the behaviour is actually broken.
    std::thread::sleep(std::time::Duration::from_secs(5));
    let _ = unsafe { kill(child.id() as i32, 15) };
    let out = child.wait_with_output().expect("wait");
    let err = String::from_utf8_lossy(&out.stderr);

    assert!(
        err.contains("SIGHUP reloaded config"),
        "no reload in stderr:\n{err}"
    );
    // The NEW value took effect, which is the behaviour. Logging a reload that
    // changed nothing would be the vacuous version of this test.
    assert!(
        err.contains("1234 -> 4321"),
        "the new rate was not applied:\n{err}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sighup_with_a_broken_config_keeps_the_running_one() {
    // A bad edit must not take capture down — that is the moment someone most
    // needs it still running.
    let d = tmpdir("sighupbad");
    let cfg = d.join("symbiotd.toml");
    std::fs::write(&cfg, "[capture]\nrate_limit_eps = 1000\n").unwrap();
    let mut child = Command::new(bin())
        .args(["--dev", "--config", cfg.to_str().unwrap()])
        .env("SYMBIOT_DEV_DIR", d.to_str().unwrap())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");
    let sock = d.join("symbiotd.sock");
    for _ in 0..200 {
        if sock.exists() { break }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(sock.exists(), "the Agent never started");

    std::fs::write(&cfg, "[capture\nthis is not toml").unwrap();
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe { kill(child.id() as i32, 1) };
    std::thread::sleep(std::time::Duration::from_millis(800));

    // Still alive, and it said why rather than failing silently.
    assert!(child.try_wait().expect("try_wait").is_none(), "the Agent exited on a bad reload");
    let _ = unsafe { kill(child.id() as i32, 15) };
    let out = child.wait_with_output().expect("wait");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("keeping the running config"), "{err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Live rate changes take effect, which is what SIGHUP relies on.
#[test]
fn the_rate_limit_is_live_settable() {
    use symbiotd::queue::{EventQueue, QueueConfig};
    let q = EventQueue::new(QueueConfig { capacity: 10, rate_limit_eps: 1, burst: 1 });
    assert_eq!(q.rate_limit(), 1);
    q.set_rate_limit(5000);
    assert_eq!(q.rate_limit(), 5000);
    // Clamped, because a rate of zero would admit nothing and look like a
    // hung Agent rather than a misconfigured one.
    q.set_rate_limit(0);
    assert_eq!(q.rate_limit(), 1);
    let _ = q.emit("process", "start", json!({"@timestamp": "t"}));
}
