//! Network capture from `/proc/net` — real traffic, no root, no eBPF.
//!
//! **This is NOT `03-agent/02-capture-core/ebpf-network`.** That spec wants
//! kernel probes on connect/accept/close, which see every connection the
//! instant it happens and attribute it to the process that made it. This is a
//! poller, and a poller has two honest limits:
//!
//!   * a connection that opens and closes between two polls is never seen
//!   * process attribution needs `/proc/<pid>/fd`, which a non-root user can
//!     only read for their own processes
//!
//! It exists because the alternative was showing the user nothing at all. The
//! Globe, the destinations cache and the per-process rollup were all built,
//! tested and then fed by nothing, because the network probe does not exist
//! yet. A poller that misses short-lived connections still answers "what is
//! this machine talking to", which is the question the product is for.
//!
//! Every event it emits carries `symbiot.capture_method: "proc_poll"` so
//! nothing downstream mistakes it for probe data, and the unattributed count
//! is reported rather than hidden — a connection shown with no process looks
//! like a connection belonging to nothing.

use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::path::{Path, PathBuf};

use crate::netevent::{self, Conn, Direction, Proto};

/// TCP states from `include/net/tcp_states.h`. Only these two matter here:
/// `ESTABLISHED` is a live connection, `LISTEN` is an open port.
const TCP_ESTABLISHED: u8 = 1;
const TCP_LISTEN: u8 = 10;

/// One row of `/proc/net/{tcp,udp}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub local: IpAddr,
    pub local_port: u16,
    pub remote: IpAddr,
    pub remote_port: u16,
    pub state: u8,
    pub inode: u64,
    pub uid: u32,
    pub proto: Proto,
}

/// `/proc/net` writes addresses as little-endian hex words. Getting the byte
/// order wrong produces a plausible-looking address that is completely wrong,
/// which is worse than failing.
fn parse_hex_addr(s: &str) -> Option<IpAddr> {
    match s.len() {
        8 => {
            let v = u32::from_str_radix(s, 16).ok()?;
            // Each byte reversed: the kernel prints the address in host
            // order, which on x86 is little-endian.
            Some(IpAddr::V4(Ipv4Addr::from(v.swap_bytes())))
        }
        32 => {
            let mut b = [0u8; 16];
            // Four 32-bit words, each little-endian within itself.
            for w in 0..4 {
                let word = u32::from_str_radix(&s[w * 8..w * 8 + 8], 16).ok()?;
                b[w * 4..w * 4 + 4].copy_from_slice(&word.swap_bytes().to_be_bytes());
            }
            let v6 = Ipv6Addr::from(b);
            // A v4-mapped address in /proc/net/tcp6 is a v4 connection; the
            // netevent canonical form already handles this, but keeping it as
            // the mapped form here means one address shape reaches it.
            Some(IpAddr::V6(v6))
        }
        _ => None,
    }
}

fn parse_endpoint(s: &str) -> Option<(IpAddr, u16)> {
    let (a, p) = s.rsplit_once(':')?;
    Some((parse_hex_addr(a)?, u16::from_str_radix(p, 16).ok()?))
}

/// Parse one `/proc/net/*` table. A malformed line is SKIPPED rather than
/// failing the poll: this file is written by the kernel, but a new column in
/// a future version must not take capture down.
pub fn parse_table(text: &str, proto: Proto) -> Vec<Row> {
    let mut out = Vec::new();
    for line in text.lines().skip(1) {
        let f: Vec<&str> = line.split_whitespace().collect();
        // sl local rem st tx rx tr when retr uid timeout inode
        if f.len() < 12 {
            continue;
        }
        let Some((local, local_port)) = parse_endpoint(f[1]) else { continue };
        let Some((remote, remote_port)) = parse_endpoint(f[2]) else { continue };
        let Ok(state) = u8::from_str_radix(f[3], 16) else { continue };
        let Ok(uid) = f[7].parse::<u32>().or_else(|_| f[7].parse()) else { continue };
        let Ok(inode) = f[9].parse::<u64>().or_else(|_| f[11].parse()) else { continue };
        // The column layout differs slightly between kernels, so uid and
        // inode are taken by name-ish position with a fallback rather than a
        // fixed index. Both are only used for attribution, so a wrong guess
        // degrades the label rather than the connection.
        out.push(Row {
            local,
            local_port,
            remote,
            remote_port,
            state,
            inode,
            uid,
            proto,
        });
    }
    out
}

/// A socket inode mapped to the process holding it.
#[derive(Debug, Clone, Default)]
pub struct Owners {
    by_inode: HashMap<u64, (u32, String)>,
    /// How many `/proc/<pid>/fd` directories we could not read. Reported, not
    /// hidden: without root this is most of them, and a user should know that
    /// attribution is partial rather than wonder why connections have no
    /// program.
    pub unreadable_pids: u32,
    pub scanned_pids: u32,
}

impl Owners {
    pub fn get(&self, inode: u64) -> Option<&(u32, String)> {
        self.by_inode.get(&inode)
    }

    pub fn len(&self) -> usize {
        self.by_inode.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_inode.is_empty()
    }

    /// Build the map from a `/proc`-shaped tree. Taking the root as an
    /// argument is what makes this testable without being root.
    pub fn scan(proc_root: &Path) -> Owners {
        let mut me = Owners::default();
        let Ok(entries) = std::fs::read_dir(proc_root) else {
            return me;
        };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let Ok(pid) = name.parse::<u32>() else { continue };
            me.scanned_pids += 1;
            let comm = std::fs::read_to_string(e.path().join("comm"))
                .map(|s| s.trim().to_string())
                .unwrap_or_default();
            let fd_dir = e.path().join("fd");
            let Ok(fds) = std::fs::read_dir(&fd_dir) else {
                me.unreadable_pids += 1;
                continue;
            };
            for fd in fds.flatten() {
                let Ok(target) = std::fs::read_link(fd.path()) else { continue };
                let t = target.to_string_lossy();
                // `socket:[12345]`
                let Some(rest) = t.strip_prefix("socket:[") else { continue };
                let Some(num) = rest.strip_suffix(']') else { continue };
                if let Ok(inode) = num.parse::<u64>() {
                    match me.by_inode.entry(inode){std::collections::hash_map::Entry::Vacant(e)=>{e.insert((pid,comm.clone()));},std::collections::hash_map::Entry::Occupied(mut e)=>{if e.get().0!=pid{e.insert((0,"shared socket; owner ambiguous".into()));}}}
                }
            }
        }
        me
    }
}

/// The poller's own state: which flows it has already reported.
pub struct NetSource {
    proc_root: PathBuf,
    /// inode -> the flow we reported, so a closed socket can be reported as
    /// an END with the same identity.
    live: HashMap<u64, Conn>,
    identities: HashMap<u64, Value>,
    /// Listening ports already reported, so `network/start` fires once per
    /// port rather than on every poll.
    listening: HashSet<(String, u16)>,
    include_loopback: bool,
    /// Counters for `system.status`, so the limits are visible.
    pub unattributed: u64,
    pub polls: u64,
}

impl NetSource {
    pub fn new(proc_root: impl Into<PathBuf>, include_loopback: bool) -> Self {
        Self {
            proc_root: proc_root.into(),
            live: HashMap::new(),
            identities: HashMap::new(),
            listening: HashSet::new(),
            include_loopback,
            unattributed: 0,
            polls: 0,
        }
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.proc_root.join("net").join(name)).unwrap_or_default()
    }

    /// One poll: read the tables, diff against what we reported last time,
    /// and emit the differences.
    ///
    /// Diffing rather than reporting everything each time is the whole point:
    /// a connection should produce one event when it appears and one when it
    /// goes, not one per poll for as long as it lives.
    pub fn poll(&mut self, now: &str) -> Vec<Value> {
        self.polls += 1;
        let mut rows = Vec::new();
        for (file, proto) in [
            ("tcp", Proto::Tcp),
            ("tcp6", Proto::Tcp),
            ("udp", Proto::Udp),
            ("udp6", Proto::Udp),
        ] {
            rows.extend(parse_table(&self.read(file), proto));
        }
        let owners = Owners::scan(&self.proc_root);
        let mut out = Vec::new();
        let mut seen: HashSet<u64> = HashSet::new();

        for r in &rows {
            // A listening socket is an open PORT, not a connection.
            if r.proto == Proto::Tcp && r.state == TCP_LISTEN {
                let key = (netevent::canonical_ip(r.local), r.local_port);
                if self.listening.insert(key) {
                    let (pid, comm) = owners
                        .get(r.inode)
                        .cloned()
                        .unwrap_or((0, "unknown".to_string()));
                    let mut e = netevent::listen_event(
                        pid, &comm, None, r.local, r.local_port, now,
                    );
                    enrich_identity(&mut e,&self.proc_root,pid);
                    mark(&mut e, owners.get(r.inode).is_some_and(|(pid, _)| *pid != 0));
                    out.push(e);
                }
                continue;
            }
            // UDP has no state, so an entry with a real peer is a flow.
            let established = match r.proto {
                Proto::Tcp => r.state == TCP_ESTABLISHED,
                Proto::Udp => r.remote_port != 0,
            };
            if !established {
                continue;
            }
            seen.insert(r.inode);
            if self.live.contains_key(&r.inode) {
                continue; // already reported
            }

            let (pid, comm) = owners
                .get(r.inode)
                .cloned()
                .unwrap_or((0, "unknown".to_string()));
            if pid==0 {
                self.unattributed += 1;
            }
            let c = Conn {
                pid,
                comm,
                executable: None,
                saddr: r.local,
                sport: r.local_port,
                daddr: r.remote,
                dport: r.remote_port,
                proto: r.proto,
                // A poller cannot see who initiated. An ephemeral local port
                // against a well-known remote one is almost always outbound;
                // the reverse is almost always inbound. Guessing is better
                // than omitting the field, but only if the guess is stated —
                // `direction_confidence` says so.
                direction: if r.local_port >= 32768 && r.remote_port < 32768 {
                    Direction::Outbound
                } else if r.local_port < 32768 && r.remote_port >= 32768 {
                    Direction::Inbound
                } else {
                    Direction::Outbound
                },
            };
            let Some(dir) = netevent::loopback_gate(&c, self.include_loopback) else {
                continue;
            };
            let mut e = netevent::connection_event(&c, dir, now);
            e["network"]["direction_confidence"] = json!("inferred_from_ports");
            enrich_identity(&mut e,&self.proc_root,pid);
            self.identities.insert(r.inode,e["process"].clone());
            mark(&mut e, pid != 0);
            out.push(e);
            self.live.insert(r.inode, c);
        }

        // Anything we had and no longer see has closed.
        let gone: Vec<u64> = self.live.keys().copied().filter(|i| !seen.contains(i)).collect();
        for inode in gone {
            if let Some(c) = self.live.remove(&inode) {
                // A poller never knows the byte counts — /proc/net has queue
                // depths, not totals. Reporting 0 would be a lie, so the
                // fields are ABSENT and the event says why.
                let mut e = netevent::end_event(&c, 0, 0, 0, now);
                if let Some(identity)=self.identities.remove(&inode){e["process"]=identity;}
                e["source"]["bytes"] = Value::Null;
                e["destination"]["bytes"] = Value::Null;
                e["network"]["bytes"] = Value::Null;
                e["event"]["duration"] = Value::Null;
                e["symbiot"] = json!({
                    "capture_method": "proc_poll",
                    "note": "byte counts and duration need the kernel probe",
                });
                out.push(e);
            }
        }
        out
    }

    /// For `system.status`: the limits, stated.
    pub fn status(&self, owners_unreadable: u32) -> Value {
        json!({
            "method": "proc_poll",
            "polls": self.polls,
            "unattributed_flows": self.unattributed,
            "pids_unreadable": owners_unreadable,
            "limits": [
                "a connection that opens and closes between polls is not seen",
                "process attribution needs root for other users' processes",
                "byte counts and duration need the kernel probe",
            ],
        })
    }

    pub fn set_include_loopback(&mut self,enabled:bool){
        self.include_loopback=enabled;
        if !enabled{self.live.retain(|_,c|netevent::loopback_gate(c,false).is_some());self.identities.retain(|inode,_|self.live.contains_key(inode));}
    }
    pub fn live_count(&self) -> usize {
        self.live.len()
    }
}

/// Mark every event with how it was captured, so nothing downstream mistakes
/// a poll for probe data.
fn mark(e: &mut Value, attributed: bool) {
    let obj = e["symbiot"].as_object_mut();
    match obj {
        Some(o) => {
            o.insert("capture_method".into(), json!("proc_poll"));
            if !attributed {
                o.insert("attribution".into(), json!("unknown_process"));
            }
        }
        None => {
            e["symbiot"] = if attributed {
                json!({"capture_method": "proc_poll"})
            } else {
                json!({"capture_method": "proc_poll", "attribution": "unknown_process"})
            };
        }
    }
}

fn enrich_identity(e:&mut Value,root:&Path,pid:u32){let identity=crate::identity::read(root,pid);if let Some(fields)=identity.as_object(){for(k,v)in fields {e["process"][k]=v.clone();}}}

#[cfg(test)]mod shared_ownership_test{use super::*;#[test]fn an_inherited_socket_has_no_guessed_single_owner(){let root=std::env::temp_dir().join(format!("symbiot-gpt-shared-socket-{}",std::process::id()));for pid in [42,43]{let dir=root.join(pid.to_string());std::fs::create_dir_all(dir.join("fd")).unwrap();std::fs::write(dir.join("comm"),"helper").unwrap();std::os::unix::fs::symlink("socket:[12345]",dir.join("fd/3")).unwrap();}let owners=Owners::scan(&root);assert_eq!(owners.get(12345).unwrap().0,0);std::fs::remove_dir_all(root).unwrap();}}
