# Product Spec: eBPF Process Capture

**Section:** 03-agent/02-capture-core · **Spec:** ebpf-process
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Capture every program start, exit and fork live, with parent, user, arguments (redacted) and lineage.

## Problem
Process activity is the backbone of detection; polling the process list misses short-lived programs entirely.

## Goals
- exec/exit/fork events live
- Lineage up to 16 ancestors
- Arguments captured and redacted
- Executable hash on first sight

## Non-goals
- Blocking execution (that would need BPF LSM; out of scope)
- Container-internal PID namespaces translation beyond host PIDs + `process.container.id`

## Behavior
1. Every `execve`/`execveat` produces one `process/start` event with pid, ppid, name, executable, args, uid, cwd within 20 ms p99.
2. A program that starts and exits within 1 ms still produces both `process/start` and `process/end` events.
3. `process/end` carries `process.exit_code`; termination by signal sets `event.outcome: failure` and tag `signal:<name>`.
4. `process.lineage` lists names from the oldest known ancestor to the process, max 16, using an in-memory table rebuilt from `/proc` at startup.
5. Arguments longer than 4 KB total are truncated and tagged `truncated`; arguments pass through the Redactor before emit.
6. The SHA-256 of an executable is computed at most once per (inode, mtime) and set in `process.hash.sha256`; hashing runs off the event path and adds a follow-up `process/change` event when ready.
7. Processes inside a container get `process.container.id` from their cgroup path.
8. If the ring buffer overflows, lost-sample counts are reported to metrics and an `agent/error` tagged `capture_loss` is emitted at most once per 10 s.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Pro view shows pid/ppid, full executable path, uid/gid, cgroup, exe hash, lineage chain.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `process/start` | exec |
| `process/end` | exit |
| `process/change` | exe hash resolved |

## Config
Under `[capture.process]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.process.enabled` | bool | `true` | — |
| `capture.process.hash_executables` | bool | `true` | — |
| `capture.process.ringbuf_kb` | int | `4096` | 512–65536 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
