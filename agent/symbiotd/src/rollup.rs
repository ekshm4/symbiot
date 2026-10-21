//! Process ↔ network rollup — `03-agent/03-event-pipeline/process-network-rollup`.
//!
//! "Chrome · 45 connections · all clean" without scanning raw events.
//! Reads verdicts from the known-destinations cache so every consumer sees
//! the same numbers.

use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::destinations::{Table, Verdict};

/// Behaviour 5: at most one publish per process per second.
pub const CHANNEL_THROTTLE: Duration = Duration::from_secs(1);

/// Behaviour 7: Symbiot's own processes, so views can label them.
const SELF_EXES: [&str; 4] = ["symbiotd", "symbiot-mediad", "symbiot-app", "symbiot-sandbox"];

/// A process identity. pid alone is not one: pids are reused, and a rollup
/// that merged a dead pid with its replacement would attribute one program's
/// connections to another.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Pid {
    pub pid: u32,
    pub start_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Counts {
    pub open: u32,
    pub total: u32,
    pub unique_destinations: usize,
    pub bytes_out: u64,
    pub bytes_in: u64,
    /// Behaviour 1: destination counts BY VERDICT, joined from the cache.
    pub ok: u32,
    pub watch: u32,
    pub flagged: u32,
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub pid: Pid,
    pub exe: String,
    pub exe_hash: String,
    pub counts: Counts,
    pub dests: Vec<String>,
    pub exited_at: Option<u64>,
    /// Behaviour 7.
    pub is_self: bool,
    last_seen_ms: u64,
}

/// One connection event, start or end.
pub struct Conn<'a> {
    pub pid: Pid,
    pub exe: &'a str,
    pub exe_hash: &'a str,
    pub dest_ip: &'a str,
    pub bytes_out: u64,
    pub bytes_in: u64,
    /// false for the connection's end.
    pub open: bool,
    pub now_ms: u64,
}

pub struct Rollup {
    procs: HashMap<Pid, Entry>,
    /// Behaviour 2's fold target: per-executable totals, which outlive pids.
    exes: HashMap<String, Counts>,
    exe_dests: HashMap<String, Vec<String>>,
    keep_exited: Duration,
    max_processes: usize,
    last_published: HashMap<Pid, Instant>,
}

impl Rollup {
    pub fn new(keep_exited_min: u64, max_processes: usize) -> Self {
        Self {
            procs: HashMap::new(),
            exes: HashMap::new(),
            exe_dests: HashMap::new(),
            keep_exited: Duration::from_secs(keep_exited_min * 60),
            max_processes: max_processes.max(1),
            last_published: HashMap::new(),
        }
    }

    /// Behaviour 1. `table` supplies the verdicts; the rollup never decides
    /// one itself, or the Globe and the destinations view would disagree.
    pub fn on_event(&mut self, c: &Conn, table: &Table) {
        let is_self = is_self_exe(c.exe);
        let e = self.procs.entry(c.pid.clone()).or_insert_with(|| Entry {
            pid: c.pid.clone(),
            exe: c.exe.to_string(),
            exe_hash: c.exe_hash.to_string(),
            counts: Counts::default(),
            dests: Vec::new(),
            exited_at: None,
            is_self,
            last_seen_ms: c.now_ms,
        });
        e.last_seen_ms = c.now_ms;
        if c.open {
            e.counts.open += 1;
            e.counts.total += 1;
        } else {
            e.counts.open = e.counts.open.saturating_sub(1);
        }
        e.counts.bytes_out += c.bytes_out;
        e.counts.bytes_in += c.bytes_in;
        if !e.dests.iter().any(|d| d == c.dest_ip) {
            e.dests.push(c.dest_ip.to_string());
        }
        e.counts.unique_destinations = e.dests.len();
        recount(&mut e.counts, &e.dests, table);
        self.evict_if_needed();
    }

    /// Behaviour 2: an exited process stays queryable for the keep window.
    pub fn on_exit(&mut self, pid: &Pid, now_ms: u64) {
        if let Some(e) = self.procs.get_mut(pid) {
            e.exited_at = Some(now_ms);
            e.counts.open = 0;
        }
    }

    /// Behaviour 2's fold. Called on a timer; takes `now_ms` so the window is
    /// testable without sleeping for half an hour.
    pub fn fold_expired(&mut self, now_ms: u64, table: &Table) -> usize {
        let keep = self.keep_exited.as_millis() as u64;
        let folding: Vec<Pid> = self
            .procs
            .values()
            .filter(|e| e.exited_at.is_some_and(|t| now_ms.saturating_sub(t) >= keep))
            .map(|e| e.pid.clone())
            .collect();
        for pid in &folding {
            let e = self.procs.remove(pid).expect("just listed");
            self.fold_one(e, table);
        }
        folding.len()
    }

    fn fold_one(&mut self, e: Entry, table: &Table) {
        if e.exe_hash.is_empty(){return;} // Unknown digests must never merge unrelated executables.
        let dests = self.exe_dests.entry(e.exe_hash.clone()).or_default();
        for d in &e.dests {
            if !dests.iter().any(|x| x == d) {
                dests.push(d.clone());
            }
        }
        let dests = dests.clone();
        let c = self.exes.entry(e.exe_hash).or_default();
        c.total += e.counts.total;
        c.bytes_out += e.counts.bytes_out;
        c.bytes_in += e.counts.bytes_in;
        c.unique_destinations = dests.len();
        recount(c, &dests, table);
    }

    /// Behaviour 4: sorted by connection count, filtered by pid or exe_hash.
    pub fn snapshot(&self, pid: Option<&Pid>, exe_hash: Option<&str>) -> Vec<Entry> {
        let mut out: Vec<Entry> = self
            .procs
            .values()
            .filter(|e| pid.is_none_or(|p| &e.pid == p))
            .filter(|e| exe_hash.is_none_or(|h| e.exe_hash == h))
            .cloned()
            .collect();
        out.sort_by(|a, b| {
            b.counts
                .total
                .cmp(&a.counts.total)
                .then_with(|| a.exe.cmp(&b.exe))
        });
        out
    }

    /// Behaviour 4's second tool.
    pub fn destinations(&self, pid: Option<&Pid>, exe_hash: Option<&str>, table: &Table) -> Vec<Value> {
        let mut ips: Vec<String> = Vec::new();
        for e in self.snapshot(pid, exe_hash) {
            for d in e.dests {
                if !ips.contains(&d) {
                    ips.push(d);
                }
            }
        }
        if let Some(h) = exe_hash {
            for d in self.exe_dests.get(h).into_iter().flatten() {
                if !ips.contains(d) {
                    ips.push(d.clone());
                }
            }
        }
        ips.into_iter()
            .map(|ip| {let key=Table::key_for(&ip);match table.get(&key){Some(r)=>{let mut v=crate::destinations::to_json(r,table.verdict(&key));v["ip"]=json!(ip);v},None=>json!({"ip":ip,"verdict":null})}})
            .collect()
    }

    /// Folded per-executable totals, for the Services Tree.
    pub fn exe_totals(&self, exe_hash: &str) -> Option<&Counts> {
        self.exes.get(exe_hash)
    }

    /// Behaviour 5.
    pub fn should_publish(&mut self, pid: &Pid, now: Instant) -> bool {
        match self.last_published.get(pid) {
            Some(t) if now.duration_since(*t) < CHANNEL_THROTTLE => false,
            _ => {
                self.last_published.insert(pid.clone(), now);
                true
            }
        }
    }

    pub fn tracked(&self) -> usize {
        self.procs.len()
    }

    /// Behaviour 6: cap the tracked set, oldest EXITED first, and never drop
    /// a running process — a program dropped while it is still talking is the
    /// one case where the rollup would be silently wrong about the present.
    fn evict_if_needed(&mut self) {
        while self.procs.len() > self.max_processes {
            let victim = self
                .procs
                .values()
                .filter(|e| e.exited_at.is_some())
                .min_by_key(|e| e.exited_at.unwrap_or(u64::MAX))
                .map(|e| e.pid.clone());
            match victim {
                Some(p) => {
                    self.procs.remove(&p);
                    self.last_published.remove(&p);
                }
                // All running: keep them all rather than lie about the
                // present. The cap is a target, not a hard ceiling.
                None => break,
            }
        }
    }
}

fn recount(c: &mut Counts, dests: &[String], table: &Table) {
    c.ok = 0;
    c.watch = 0;
    c.flagged = 0;
    for d in dests {
        match table.verdict(d).unwrap_or(Verdict::Ok) {
            Verdict::Ok => c.ok += 1,
            Verdict::Watch => c.watch += 1,
            Verdict::Flagged => c.flagged += 1,
        }
    }
}

pub fn is_self_exe(exe: &str) -> bool {
    let base = exe.rsplit('/').next().unwrap_or(exe);
    SELF_EXES.contains(&base)
}

/// Behaviour 3: worst verdict wins, and the line names WHICH destination and
/// why. "1 connection · flagged" without the reason sends the user back to
/// the raw events, which is the thing this rollup exists to avoid.
pub fn verdict_line(e: &Entry, table: &Table, reason_for: impl Fn(&str) -> Option<String>) -> String {
    let worst = e
        .dests
        .iter()
        .map(|d| (table.verdict(d).unwrap_or(Verdict::Ok), d))
        .max_by_key(|(v, _)| match v {
            Verdict::Flagged => 2,
            Verdict::Watch => 1,
            Verdict::Ok => 0,
        });
    let name = e.exe.rsplit('/').next().unwrap_or(&e.exe);
    let conns = e.counts.total;
    let plural = if conns == 1 { "connection" } else { "connections" };
    match worst {
        Some((Verdict::Ok, _)) | None => format!("{name} · {conns} {plural} · all clean"),
        Some((v, d)) => {
            let reason = reason_for(d).unwrap_or_else(|| d.to_string());
            format!("{name} · {conns} {plural} · {}: {reason}", v.as_str())
        }
    }
}

/// Behaviour 4's descriptors. Both are reads, so no confirm and no actor
/// restriction beyond the read set.
pub fn tool_descriptors() -> Vec<Value> {
    ["network.process_rollup", "network.process_destinations"]
        .iter()
        .map(|n| {
            json!({"name": n, "effect": "read", "reversible": null,
                   "confirm": false,
                   "actors": ["human", "remote_human", "copilot", "operator",
                              "coding_agent", "remote_operator"]})
        })
        .collect()
}
