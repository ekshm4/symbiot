//! Executable hashing and container identity —
//! `03-agent/02-capture-core/ebpf-process` behaviours 6 and 7.
//!
//! Behaviour 6 has two halves that matter more than the hashing itself: the
//! cache key is (inode, mtime) rather than the path, and the work happens OFF
//! the event path. A capture agent that hashed a 200 MB binary inline would
//! stall the probe's ring buffer and lose events — which is the failure the
//! hash was meant to help investigate.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

/// Behaviour 4's cap is 16 ancestors; this is the hash read buffer.
const READ_CHUNK: usize = 64 * 1024;

/// The cache key. The PATH is deliberately not part of it: the same inode
/// reached through two paths (a hardlink, or /usr/bin vs /bin) is the same
/// bytes, and hashing it twice is wasted work. Conversely a path whose inode
/// changed is a DIFFERENT program, and keying on the path would serve the old
/// hash for a replaced binary — exactly the case a user is checking for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId {
    pub inode: u64,
    pub mtime_ns: i128,
    /// Size is in the key too: an attacker who preserves mtime still has to
    /// match the size to reuse a cached hash.
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashState {
    /// Already known, no work needed.
    Cached,
    /// Queued; a `process/change` event follows when it is ready.
    Queued,
}

#[derive(Default)]
pub struct HashCache {
    known: HashMap<FileId, String>,
    queued: Vec<(FileId, String)>,
    /// How many times a hash was served from the cache, for `system.status`.
    hits: u64,
    misses: u64,
    /// Files hashed, so a test can prove the work happened at most once.
    computed: u64,
}

impl HashCache {
    pub fn hits(&self) -> u64 {
        self.hits
    }

    pub fn misses(&self) -> u64 {
        self.misses
    }

    pub fn computed(&self) -> u64 {
        self.computed
    }

    pub fn len(&self) -> usize {
        self.known.len()
    }

    pub fn is_empty(&self) -> bool {
        self.known.is_empty()
    }

    pub fn queued_len(&self) -> usize {
        self.queued.len()
    }

    /// Behaviour 6: ask for a hash. Returns it if known; otherwise queues the
    /// work and returns None, so the caller emits `process/start` NOW and the
    /// hash follows.
    pub fn lookup(&mut self, id: FileId, path: &str) -> (Option<String>, HashState) {
        match self.known.get(&id) {
            Some(h) => {
                self.hits += 1;
                (Some(h.clone()), HashState::Cached)
            }
            None => {
                self.misses += 1;
                // Queue once per id, however many processes exec it.
                if !self.queued.iter().any(|(q, _)| *q == id) {
                    self.queued.push((id, path.to_string()));
                }
                (None, HashState::Queued)
            }
        }
    }

    /// Drain the queue and hash each file. Called on the hashing thread, never
    /// from the poll loop. Returns one `process/change` event per file that
    /// hashed successfully.
    pub fn drain_queue(&mut self, now: &str) -> Vec<Value> {
        let work: Vec<(FileId, String)> = self.queued.drain(..).collect();
        let mut out = Vec::new();
        for (id, path) in work {
            // Another exec of the same binary may have been served from the
            // cache while this sat in the queue.
            if self.known.contains_key(&id) {
                continue;
            }
            match hash_file(&path) {
                Ok(h) => {
                    self.computed += 1;
                    self.known.insert(id, h.clone());
                    out.push(change_event(&path, &h, now));
                }
                // A binary that was replaced or deleted between the exec and
                // the hash is not an error worth an event: the process is
                // already gone or running from an unlinked inode.
                Err(_) => {}
            }
        }
        out
    }

    /// Insert a known hash directly, for the test fixtures and for a hash
    /// recovered from storage across a restart.
    pub fn insert(&mut self, id: FileId, hash: String) {
        self.known.insert(id, hash);
    }
}

/// `process/change` — behaviour 6's follow-up event.
pub fn change_event(executable: &str, sha256: &str, now: &str) -> Value {
    json!({
        "@timestamp": now,
        "event": {"kind": "event", "category": "process", "type": "change",
                  "action": "hash_ready", "outcome": "success",
                  "module": "capture.process"},
        "process": {"executable": executable, "hash": {"sha256": sha256}},
    })
}

/// Hash a file in chunks. Never reads the whole file into memory: an
/// executable can be hundreds of megabytes, and this runs on a machine the
/// user is also using.
pub fn hash_file(path: &str) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; READ_CHUNK];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex(&h.finalize())
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Read a file's identity. Uses metadata only — this never opens the file, so
/// asking about a program is cheap even when hashing it would not be.
pub fn file_id(path: &Path) -> std::io::Result<FileId> {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(path)?;
    Ok(FileId {
        inode: m.ino(),
        mtime_ns: m.mtime() as i128 * 1_000_000_000 + m.mtime_nsec() as i128,
        size: m.size(),
    })
}

/// Behaviour 7: the container id from a cgroup path.
///
/// Every runtime writes it differently, and the id is what joins a Symbiot
/// finding to `docker ps` output, so a near-miss is worse than nothing: a
/// truncated or prefixed id looks right and matches no container.
pub fn container_id(cgroup: &str) -> Option<String> {
    // The last path segment carries the id on every runtime seen so far.
    for seg in cgroup.trim().rsplit('/') {
        if seg.is_empty() {
            continue;
        }
        // systemd slices: docker-<id>.scope, crio-<id>.scope,
        // libpod-<id>.scope, cri-containerd-<id>.scope.
        let s = seg.strip_suffix(".scope").unwrap_or(seg);
        let s = s
            .strip_prefix("cri-containerd-")
            .or_else(|| s.strip_prefix("containerd-"))
            .or_else(|| s.strip_prefix("docker-"))
            .or_else(|| s.strip_prefix("crio-"))
            .or_else(|| s.strip_prefix("libpod-"))
            .unwrap_or(s);
        // Kubernetes cgroupfs driver: .../docker/<id> or .../crio-<id>
        if is_container_id(s) {
            return Some(s.to_string());
        }
    }
    None
}

/// A container id is 64 hex characters. Accepting a shorter string would
/// match a pod uid or a slice name and attribute a process to the wrong
/// container.
fn is_container_id(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Read a pid's cgroup and extract its container id. Returns None for a
/// process on the host, which is the common case and not an error.
pub fn container_of_pid(proc_root: &Path, pid: u32) -> Option<String> {
    let text = std::fs::read_to_string(proc_root.join(pid.to_string()).join("cgroup")).ok()?;
    // cgroup v2 has one line (`0::<path>`); v1 has one per controller, and
    // any of them carries the same id.
    text.lines().find_map(|l| container_id(l.rsplit(':').next().unwrap_or(l)))
}
