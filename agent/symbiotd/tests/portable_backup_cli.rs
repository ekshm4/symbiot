use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use symbiotd::store::EventStore;

fn seed(path: &Path, key: &str, identity: &str, marker: &str) {
    let store = EventStore::open(path, key).unwrap();
    store
        .module("runtime")
        .put("agent_id", &serde_json::json!(identity))
        .unwrap();
    store
        .module("test.backup")
        .put("marker", &serde_json::json!(marker))
        .unwrap();
}

fn read_until(master: &File, buffered: &mut Vec<u8>, needle: &[u8]) {
    let deadline = std::time::Instant::now() + Duration::from_secs(90);
    while !buffered
        .windows(needle.len())
        .any(|window| window == needle)
    {
        assert!(
            std::time::Instant::now() < deadline,
            "timed out waiting for {:?}; output so far: {}",
            String::from_utf8_lossy(needle),
            String::from_utf8_lossy(buffered)
        );
        let mut pollfd = libc::pollfd {
            fd: master.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let rc = unsafe { libc::poll(&mut pollfd, 1, 1000) };
        if rc == 0 {
            continue;
        }
        assert!(rc > 0, "PTY poll failed");
        let mut chunk = [0u8; 1024];
        match (&*master).read(&mut chunk) {
            Ok(0) => panic!(
                "PTY closed before prompt {:?}: {}",
                String::from_utf8_lossy(needle),
                String::from_utf8_lossy(buffered)
            ),
            Ok(n) => buffered.extend_from_slice(&chunk[..n]),
            Err(error) if error.raw_os_error() == Some(libc::EIO) => panic!(
                "CLI exited before prompt {:?}: {}",
                String::from_utf8_lossy(needle),
                String::from_utf8_lossy(buffered)
            ),
            Err(error) => panic!("PTY read failed: {error}"),
        }
    }
}

fn run_with_tty(args: &[String], responses: &[(&[u8], &str)]) -> (i32, Vec<u8>) {
    let mut master_fd = -1;
    let mut slave_fd = -1;
    assert_eq!(
        unsafe {
            libc::openpty(
                &mut master_fd,
                &mut slave_fd,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
            )
        },
        0
    );
    unsafe {
        libc::fcntl(master_fd, libc::F_SETFD, libc::FD_CLOEXEC);
    }
    let mut master = unsafe { File::from_raw_fd(master_fd) };
    let slave = unsafe { File::from_raw_fd(slave_fd) };
    let stdin = slave.try_clone().unwrap();
    let stdout = slave.try_clone().unwrap();
    let binary = std::env::var_os("SYMBIOT_TEST_CLI_BIN")
        .unwrap_or_else(|| env!("CARGO_BIN_EXE_symbiot").into());
    let mut command = Command::new(binary);
    command
        .args(args)
        .stdin(Stdio::from(stdin))
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(slave));
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::ioctl(0, libc::TIOCSCTTY, 0) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = command.spawn().unwrap();
    let mut transcript = Vec::new();
    for (prompt, response) in responses {
        read_until(&master, &mut transcript, prompt);
        master.write_all(response.as_bytes()).unwrap();
        master.write_all(b"\n").unwrap();
    }
    loop {
        let mut pollfd = libc::pollfd {
            fd: master.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let rc = unsafe { libc::poll(&mut pollfd, 1, 1000) };
        if rc > 0 {
            let mut chunk = [0u8; 2048];
            match (&master).read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => transcript.extend_from_slice(&chunk[..n]),
                Err(error) if error.raw_os_error() == Some(libc::EIO) => break,
                Err(error) => panic!("PTY read failed: {error}"),
            }
        } else if rc == 0 {
            if let Some(status) = child.try_wait().unwrap() {
                return (status.code().unwrap_or(1), transcript);
            }
        } else {
            panic!("PTY poll failed");
        }
    }
    let status = child.wait().unwrap();
    (status.code().unwrap_or(1), transcript)
}

#[test]
fn cli_backup_and_confirmed_restore_use_hidden_passphrases_and_preserve_recovery_copy() {
    let dir = std::env::temp_dir().join(format!("symbiot-backup-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let db = dir.join("events.db");
    let key_path = dir.join("storage.key");
    let key = "ac".repeat(32);
    fs::write(&key_path, &key).unwrap();
    fs::set_permissions(&key_path, fs::Permissions::from_mode(0o600)).unwrap();
    seed(&db, &key, "agent-cli", "before-backup");
    let socket = dir.join("symbiotd.sock");
    let lock = dir.join("symbiotd.lock");
    let portable = dir.join("agent.symbiot");
    let common = vec![
        "--db".into(),
        db.display().to_string(),
        "--key".into(),
        key_path.display().to_string(),
        "--lock".into(),
        lock.display().to_string(),
        "--socket".into(),
        socket.display().to_string(),
    ];
    let mut backup_args = vec![
        "backup".to_owned(),
        "--output".into(),
        portable.display().to_string(),
    ];
    backup_args.extend(common.clone());
    let (code, backup_output) = run_with_tty(
        &backup_args,
        &[
            (b"New portable backup passphrase: ", "test passphrase 2026"),
            (
                b"Repeat portable backup passphrase: ",
                "test passphrase 2026",
            ),
        ],
    );
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&backup_output));
    assert!(
        !String::from_utf8_lossy(&backup_output).contains("test passphrase 2026"),
        "passphrase was echoed to the terminal"
    );
    assert!(portable.exists());

    seed(&db, &key, "agent-cli", "state-after-backup");
    let mut restore_args = vec![
        "restore".to_owned(),
        "--input".into(),
        portable.display().to_string(),
    ];
    restore_args.extend(common);
    let (code, restore_output) = run_with_tty(
        &restore_args,
        &[
            (b"Type RESTORE to continue: ", "RESTORE"),
            (b"Portable backup passphrase: ", "test passphrase 2026"),
        ],
    );
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&restore_output));
    assert!(
        !String::from_utf8_lossy(&restore_output).contains("test passphrase 2026"),
        "passphrase was echoed to the terminal"
    );
    let restored = EventStore::open(&db, &key).unwrap();
    assert_eq!(
        restored
            .module("test.backup")
            .get("marker")
            .unwrap()
            .unwrap(),
        "before-backup"
    );
    let recovery = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.contains("pre-restore"))
        })
        .expect("CLI retains a recovery copy");
    assert_eq!(
        EventStore::open(&recovery, &key)
            .unwrap()
            .module("test.backup")
            .get("marker")
            .unwrap()
            .unwrap(),
        "state-after-backup"
    );
    let _ = fs::remove_dir_all(dir);
}
