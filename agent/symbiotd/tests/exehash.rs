//! `03-agent/02-capture-core/ebpf-process` behaviours 6 and 7.

use std::path::Path;
use symbiotd::exehash::*;

const NOW: &str = "2026-10-13T10:00:00Z";

struct Tmp(std::path::PathBuf);
impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tmpdir(tag: &str) -> Tmp {
    let d = std::env::temp_dir().join(format!("symbiotd-hash-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    Tmp(d)
}

/// 6. The SHA-256 is computed at most once per (inode, mtime), off the event
///    path, with a `process/change` event when it is ready.
#[test]
fn exe_hash_cached() {
    // The hash itself must be a real SHA-256 — this is the value a user
    // compares against a vendor's published digest, so a near-miss is worse
    // than no hash at all. These are the published vectors.
    assert_eq!(
        hash_bytes(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hash_bytes(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let t = tmpdir("cache");
    let exe = t.0.join("hello");
    std::fs::write(&exe, b"#!/bin/sh\necho hello\n").expect("write");
    let path = exe.to_string_lossy().to_string();
    let id = file_id(&exe).expect("metadata");

    let mut c = HashCache::default();

    // First ask: not known, so NO hash is returned and the work is queued.
    // The caller emits process/start immediately — a capture agent that
    // hashed a 200 MB binary inline would stall the ring buffer and lose the
    // very events the hash exists to investigate.
    let (h, state) = c.lookup(id, &path);
    assert!(h.is_none(), "the first exec must not block on hashing");
    assert_eq!(state, HashState::Queued);
    assert_eq!(c.queued_len(), 1);
    assert_eq!(c.computed(), 0, "nothing was hashed on the event path");

    // The queue runs off-path and produces the follow-up event.
    let events = c.drain_queue(NOW);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["event"]["category"], "process");
    assert_eq!(events[0]["event"]["type"], "change");
    assert_eq!(events[0]["event"]["action"], "hash_ready");
    assert_eq!(events[0]["process"]["executable"], path);
    let hash = events[0]["process"]["hash"]["sha256"].as_str().expect("hash").to_string();
    assert_eq!(hash.len(), 64, "a SHA-256 is 64 hex characters");
    assert_eq!(hash, hash_file(&path).expect("hash the file directly"));
    assert_eq!(c.computed(), 1);

    // Second ask for the SAME id: served from cache, no work, no new event.
    let (h, state) = c.lookup(id, &path);
    assert_eq!(h.as_deref(), Some(hash.as_str()));
    assert_eq!(state, HashState::Cached);
    assert_eq!(c.drain_queue(NOW).len(), 0, "nothing queued, nothing emitted");
    assert_eq!(c.computed(), 1, "AT MOST once is the behaviour");
    assert_eq!(c.hits(), 1);
    assert_eq!(c.misses(), 1);

    // Many execs of the same binary queue ONE unit of work, not one each.
    let mut c2 = HashCache::default();
    for _ in 0..50 {
        c2.lookup(id, &path);
    }
    assert_eq!(c2.queued_len(), 1, "50 execs of one binary is one hash");
    assert_eq!(c2.drain_queue(NOW).len(), 1);
    assert_eq!(c2.computed(), 1);

    // A REPLACED binary is a different id, so it is hashed again. Keying on
    // the path would serve the old hash for new bytes — exactly the case a
    // user is checking for.
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(&exe, b"#!/bin/sh\necho REPLACED\n").expect("rewrite");
    let id2 = file_id(&exe).expect("metadata");
    assert_ne!(id, id2, "a rewritten file must not keep its identity");
    let (h, state) = c.lookup(id2, &path);
    assert!(h.is_none(), "the replaced binary is not served the old hash");
    assert_eq!(state, HashState::Queued);
    let events = c.drain_queue(NOW);
    let hash2 = events[0]["process"]["hash"]["sha256"].as_str().expect("hash");
    assert_ne!(hash2, hash, "different bytes, different hash");
    assert_eq!(c.computed(), 2);

    // Size is in the key, so preserving mtime is not enough to reuse a hash.
    let a = FileId { inode: 1, mtime_ns: 5, size: 100 };
    let b = FileId { inode: 1, mtime_ns: 5, size: 200 };
    assert_ne!(a, b);
    let mut c3 = HashCache::default();
    c3.insert(a, "aaa".into());
    assert_eq!(c3.lookup(a, "/x").0.as_deref(), Some("aaa"));
    assert!(c3.lookup(b, "/x").0.is_none(), "a different size is a different file");

    // The same inode reached by two paths is ONE hash: it is the same bytes.
    let link = t.0.join("hello-link");
    std::fs::hard_link(&exe, &link).expect("hardlink");
    let via_link = file_id(&link).expect("metadata");
    assert_eq!(via_link, id2, "a hardlink is the same file");
    let before = c.computed();
    let (h, state) = c.lookup(via_link, &link.to_string_lossy());
    assert_eq!(state, HashState::Cached, "the hardlink reuses the hash");
    assert_eq!(h.as_deref(), Some(hash2));
    assert_eq!(c.computed(), before, "no extra work for the same inode");

    // A binary deleted between the exec and the hash produces no event and no
    // panic: the process is already gone or running from an unlinked inode.
    let mut c4 = HashCache::default();
    c4.lookup(FileId { inode: 9, mtime_ns: 9, size: 9 }, "/nonexistent/program");
    assert_eq!(c4.drain_queue(NOW).len(), 0, "a missing file is not an event");
    assert_eq!(c4.computed(), 0);

    // Chunked reads must give the same answer as one shot, for a file larger
    // than the read buffer.
    let big = t.0.join("big");
    let bytes: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&big, &bytes).expect("write");
    assert_eq!(
        hash_file(&big.to_string_lossy()).expect("hash"),
        hash_bytes(&bytes),
        "the chunked read must match hashing the whole buffer"
    );
}

/// 7. A process inside a container gets its id from the cgroup path.
#[test]
fn container_id_from_cgroup() {
    let id = "7b8c9d0e1f2a3b4c5d6e7f8091a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4";
    assert_eq!(id.len(), 64);

    // Every runtime writes it differently, and the id is what joins a Symbiot
    // finding to `docker ps`, so each shape has to work.
    for (desc, path) in [
        ("docker cgroupfs", format!("/docker/{id}")),
        ("docker systemd", format!("/system.slice/docker-{id}.scope")),
        ("containerd", format!("/system.slice/containerd-{id}.scope")),
        ("cri-containerd", format!("/kubepods/besteffort/podabc/cri-containerd-{id}.scope")),
        ("crio", format!("/machine.slice/crio-{id}.scope")),
        ("podman", format!("/machine.slice/libpod-{id}.scope")),
        ("k8s cgroupfs", format!("/kubepods/pod1234/{id}")),
        ("trailing slash", format!("/docker/{id}/")),
    ] {
        assert_eq!(container_id(&path).as_deref(), Some(id), "{desc}: {path}");
    }

    // A process on the HOST has no container id, and that is not an error —
    // it is the common case.
    for host in [
        "/",
        "/init.scope",
        "/user.slice/user-1000.slice/session-2.scope",
        "/system.slice/symbiotd.service",
        "",
    ] {
        assert_eq!(container_id(host), None, "{host:?} is not a container");
    }

    // A near-miss must be REFUSED, not returned: a truncated or wrong-length
    // id looks right and matches no container, which is worse than nothing.
    let short = &id[..12];
    assert_eq!(container_id(&format!("/docker/{short}")), None, "12-char id refused");
    assert_eq!(
        container_id("/kubepods/pod4f3c2b1a-1111-2222-3333-444455556666"),
        None,
        "a pod uid is not a container id"
    );
    assert_eq!(
        container_id(&format!("/docker/{}z", &id[..63])),
        None,
        "non-hex is refused"
    );
    assert_eq!(
        container_id(&format!("/docker/{id}0")),
        None,
        "65 characters is refused"
    );

    // Reading it from a /proc-shaped tree, both cgroup versions.
    let t = tmpdir("cgroup");
    let v2 = t.0.join("111");
    std::fs::create_dir_all(&v2).expect("dir");
    std::fs::write(v2.join("cgroup"), format!("0::/system.slice/docker-{id}.scope\n"))
        .expect("write");
    assert_eq!(container_of_pid(&t.0, 111).as_deref(), Some(id));

    let v1 = t.0.join("222");
    std::fs::create_dir_all(&v1).expect("dir");
    std::fs::write(
        v1.join("cgroup"),
        format!("12:pids:/docker/{id}\n11:memory:/docker/{id}\n1:name=systemd:/docker/{id}\n"),
    )
    .expect("write");
    assert_eq!(container_of_pid(&t.0, 222).as_deref(), Some(id), "cgroup v1 works too");

    let host = t.0.join("333");
    std::fs::create_dir_all(&host).expect("dir");
    std::fs::write(host.join("cgroup"), "0::/user.slice/user-1000.slice\n").expect("write");
    assert_eq!(container_of_pid(&t.0, 333), None, "a host process has none");

    // A pid with no cgroup file at all does not panic.
    assert_eq!(container_of_pid(&t.0, 99999), None);
    assert_eq!(container_of_pid(Path::new("/nonexistent"), 1), None);
}
