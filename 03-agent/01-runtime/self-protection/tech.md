# Tech Spec: Self-Protection

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Runs as an internal runtime component that subscribes to file/process/syscall events (through the same routing as modules) and ships one rule file.

## Target layout
- `crates/symbiot-runtime/src/selfprotect/mod.rs` — subscriptions, tagging logic
- `crates/symbiot-runtime/src/selfprotect/probes.rs` — periodic attach verification via `aya` program info
- `crates/symbiot-runtime/rules/self.yml` — SYM-SELF-0001, SYM-SELF-0002 (self_audit, FYI)
- `crates/symbiot-runtime/src/selfprotect/unclean.rs` — run-marker file for unclean stop detection

## Proposed changes
### 1. Tagging
Match protected paths/PIDs on incoming events, re-emit tagged copies.

### 2. Probe watchdog
Query loaded program IDs; compare with expected; request re-attach via capture handle.

### 3. Unclean stop marker
Write marker on start, remove on clean stop.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `tamper_file_events` | unit |
| 2 | `tamper_ptrace_event` | integration-root |
| 3 | `probe_reattach` | integration-root |
| 4 | `unclean_stop_detected` | unit |
| 5 | `self_tamper_rule_ships` | unit |
| 6 | `self_audit_config_read` | unit |

## Rollout / migration
None — new code, no existing data or users.
