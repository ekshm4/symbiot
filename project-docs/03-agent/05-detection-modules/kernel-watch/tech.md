# Tech Spec: Kernel Watch (system-call monitoring)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `kernel_watch`. Subscribes to `syscall/*`, `process/*`, `device/access` events from capture; ensures required syscalls are in `capture.syscall.watch` by reading config (documents the dependency; does not modify capture config itself).

## Target layout
- `crates/modules/kernel_watch/src/lib.rs` — Module impl
- `crates/modules/kernel_watch/src/interpret/` — one file per detection
- `crates/modules/kernel_watch/src/session.rs` — TTY/interactive detection from lineage
- `crates/modules/kernel_watch/rules/kernel.yml` — rules

## Proposed changes
### 1. Interpreters
Pure fn(event, state) → Option<Event>; state for memfd→exec correlation (10 s window).

### 2. Rules
One per tag with fixtures.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `root_command_events` | unit |
| 2 | `privilege_gain_detection` | unit |
| 3 | `kernel_module_events` | unit |
| 4 | `ptrace_detection` | unit |
| 5 | `abnormal_exit` | unit |
| 6 | `promisc_interpreted` | unit |
| 7 | `foreign_bpf` | unit |
| 8 | `fileless_exec` | unit |
| 9 | `builtin_kernel_rules` | unit |

## Rollout / migration
None — new code, no existing data or users.
