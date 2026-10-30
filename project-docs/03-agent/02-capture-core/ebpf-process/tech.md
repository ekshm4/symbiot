# Tech Spec: eBPF Process Capture

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Tracepoints `sched/sched_process_exec`, `sched/sched_process_exit`, `sched/sched_process_fork` via aya; one shared BPF ring buffer per capture source.

## Target layout
- `crates/symbiot-capture-ebpf/src/process.rs` — BPF programs writing fixed-size records
- `crates/symbiot-capture/src/process/mod.rs` — loader, ring buffer reader task
- `crates/symbiot-capture/src/process/table.rs` — pid→info table for lineage, seeded from /proc
- `crates/symbiot-capture/src/process/hash.rs` — hash worker pool with (dev,inode,mtime) cache
- `crates/symbiot-capture/src/process/decode.rs` — record → Event

## Proposed changes
### 1. BPF programs
Records: pid, tgid, ppid, uid, gid, comm, filename, args (bounded read), cgroup id, timestamps.

### 2. Userspace reader
Poll ring buffer, decode, enrich with table data, redact, emit.

### 3. Process table
Insert on fork/exec, remove on exit with 30 s grace for late lookups.

### 4. Hash worker
Bounded queue; skip files > 256 MB.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `exec_event_emitted` | integration-root |
| 2 | `short_lived_process_seen` | integration-root |
| 3 | `exit_code_and_signal` | unit |
| 4 | `lineage_built` | unit |
| 5 | `args_truncated_and_redacted` | unit |
| 6 | `exe_hash_cached` | unit |
| 7 | `container_id_from_cgroup` | unit |
| 8 | `ringbuf_loss_reported` | unit |
| — | `exec_storm_5000_per_sec` | benchmark |
| — | `verifier_loads_5_15_and_6_8` | integration-root |

## Rollout / migration
None — new code, no existing data or users.
