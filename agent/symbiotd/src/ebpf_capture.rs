//! Process capture through the kernel probes — `03-agent/02-capture-core/ebpf-process`.
//!
//! This is the real capture source. `capture.rs`'s `/proc` poller remains as
//! the fallback for when the probes cannot load (no privilege, no BTF, a kernel
//! without the tracepoints), and `capture::Source` decides between them at
//! startup and reports which one is live.
//!
//! Events arrive from a ring buffer the probes write to, so a process that
//! lives under a millisecond is still reported with its name and arguments —
//! which is the thing S3 established `/proc` cannot do.

use ebpf_probe::{argv, cstr, lineage, prime_lineage, ProbeError, Probes};
use serde_json::{json, Value};
use std::collections::HashMap;
use symbiotd_common::{ProcEvent, EV_END, EV_START, ST_RINGBUF_FULL};

/// The module id this source reports under. It differs from the poller's on
/// purpose: an operator reading health must be able to tell which one is
/// running without inferring it from the event volume.
pub const MODULE: &str = "capture.ebpf_process";

pub struct EbpfCapture {
    probes: Probes,
    ring: aya::maps::RingBuf<aya::maps::MapData>,
    /// pid -> (ppid, comm), primed from `/proc` and kept up to date from the
    /// events themselves, for behaviour 4's lineage.
    table: HashMap<u32, (u32, String)>,
    /// Behaviour 8: the kernel's own lost-sample count at the last poll, so a
    /// rise can be reported as a delta rather than a running total.
    last_lost: u64,
}

impl EbpfCapture {
    /// Load and attach. Returns the error unchanged so the caller can report
    /// *why* it fell back rather than just that it did.
    pub fn start() -> Result<Self, ProbeError> {
        let mut probes = ebpf_probe::load()?;
        let ring = probes.take_events()?;
        Ok(Self { probes, ring, table: prime_lineage(), last_lost: 0 })
    }

    pub fn known(&self) -> usize {
        self.table.len()
    }

    pub fn offsets(&self) -> &[(&'static str, u64)] {
        &self.probes.offsets
    }

    /// Behaviour 8: how many samples the kernel dropped since the last call,
    /// because the ring buffer was full. Reported, never silent.
    pub fn lost_since_last_poll(&mut self) -> u64 {
        let total = self
            .probes
            .stats()
            .ok()
            .and_then(|s| s.get(ST_RINGBUF_FULL as usize).copied())
            .unwrap_or(self.last_lost);
        let delta = total.saturating_sub(self.last_lost);
        self.last_lost = total;
        delta
    }

    /// Drain everything the probes have produced since the last call.
    ///
    /// Non-blocking: `RingBuf::next` returns `None` when the buffer is empty,
    /// so this returns promptly on a quiet system rather than parking the
    /// capture thread where it could not notice a shutdown.
    pub fn poll(&mut self, now_rfc3339: &str) -> Vec<Value> {
        // Drain into owned records FIRST, then convert. A ring item borrows
        // the ring, and conversion needs `&mut self` to update the lineage
        // table, so doing both in one loop cannot borrow-check — and holding
        // ring items while doing other work would keep the kernel's buffer
        // from being reclaimed anyway.
        let mut raw: Vec<ProcEvent> = Vec::new();
        while let Some(item) = self.ring.next() {
            let bytes: &[u8] = &item;
            if bytes.len() >= std::mem::size_of::<ProcEvent>() {
                // The probe writes a `ProcEvent` into the ring; read it back
                // unaligned, because the ring gives no alignment guarantee.
                raw.push(unsafe {
                    std::ptr::read_unaligned(bytes.as_ptr() as *const ProcEvent)
                });
            }
        }
        raw.iter().map(|ev| self.to_event(ev, now_rfc3339)).collect()
    }

    fn to_event(&mut self, ev: &ProcEvent, now: &str) -> Value {
        let comm = cstr(&ev.comm);
        let exe = cstr(&ev.exe);
        match ev.kind {
            EV_START => {
                self.table.insert(ev.pid, (ev.ppid, comm.clone()));
                let args = argv(&ev.args, ev.args_len);
                let mut v = json!({
                    "@timestamp": now,
                    "event": {"kind": "event", "category": "process", "type": "start",
                              "action": "exec", "outcome": "success", "module": MODULE},
                    "process": {
                        "pid": ev.pid, "ppid": ev.ppid,
                        "name": if comm.is_empty() { exe.clone() } else { comm.clone() },
                        "executable": exe,
                        "args": args,
                        // Behaviour 4: oldest ancestor first.
                        "lineage": lineage(&self.table, ev.pid),
                    },
                    "user": {"id": ev.uid},
                });
                if ev.args_truncated != 0 {
                    // Behaviour 5: truncation is stated, never silent. A
                    // consumer that cannot tell a complete argv from a clipped
                    // one will draw conclusions from the missing part.
                    v["process"]["args_truncated"] = json!(true);
                }
                if ev.cgroup_id != 0 {
                    v["process"]["cgroup_id"] = json!(ev.cgroup_id);
                }
                v
            }
            EV_END => {
                let lin = lineage(&self.table, ev.pid);
                self.table.remove(&ev.pid);
                // Behaviour 3. A signal means the process did not exit on its
                // own terms; a non-zero status means it chose to fail. Both
                // come from the probe's exit_group and signal_generate
                // programs, so they are real values rather than placeholders.
                let outcome = if ev.signal != 0 || ev.exit_code != 0 {
                    "failure"
                } else {
                    "success"
                };
                let mut v = json!({
                    "@timestamp": now,
                    "event": {"kind": "event", "category": "process", "type": "end",
                              "action": "exit", "outcome": outcome, "module": MODULE},
                    "process": {
                        "pid": ev.pid, "ppid": ev.ppid,
                        "name": if comm.is_empty() { exe.clone() } else { comm.clone() },
                        "executable": exe,
                        "lineage": lin,
                    },
                    "user": {"id": ev.uid},
                });
                if ev.signal != 0 {
                    v["process"]["signal"] = json!(ev.signal);
                } else {
                    // Only when no signal killed it: an exit code of 0 beside
                    // a fatal signal would read as a clean exit.
                    v["process"]["exit_code"] = json!(ev.exit_code);
                }
                v
            }
            _ => json!({
                "@timestamp": now,
                "event": {"kind": "event", "category": "process", "type": "info",
                          "action": "unknown", "outcome": "unknown", "module": MODULE},
                "process": {"pid": ev.pid},
            }),
        }
    }
}
