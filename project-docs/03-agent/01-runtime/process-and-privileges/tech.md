# Tech Spec: Process and Privileges

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Binary entry point plus the lifecycle controller in `symbiot-runtime`. It composes the internal-interface implementations handed to it; in standalone tests they are testkit fakes.

## Target layout
- `crates/symbiotd/src/main.rs` — parse CLI flags (`--config`, `--foreground`), call `runtime::run()`
- `crates/symbiot-runtime/src/lifecycle.rs` — ordered startup/shutdown of stages, timing logs
- `crates/symbiot-runtime/src/privileges.rs` — kernel check, capability drop (via `caps` crate), verification
- `crates/symbiot-runtime/src/lock.rs` — flock single-instance
- `crates/symbiot-runtime/src/signals.rs` — SIGTERM/SIGINT/SIGHUP handling with tokio
- `crates/symbiot-runtime/src/sdnotify.rs` — READY/WATCHDOG via `sd-notify` crate

## Proposed changes
### 1. Lifecycle skeleton
`Stage` trait with `start()/stop()`; `Lifecycle` runs stages in order and records durations; stop in reverse with a 5 s overall deadline.

### 2. Preflight checks
Lock, kernel version parse from `uname`, BTF presence; typed `PreflightError` mapped to exit codes 3/4.

### 3. Privilege reduction
Compute keep-set, drop from effective/permitted/bounding, then verify; failure is fatal.

### 4. Signals and systemd
Signal task feeding a `CancellationToken`; sd-notify integration behind a feature flag for tests.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `single_instance_lock` | unit |
| 2 | `kernel_requirement_check` | unit |
| 3 | `capability_drop` | integration-root |
| 4 | `startup_order` | unit |
| 5 | `graceful_shutdown` | unit |
| 6 | `sighup_reload` | unit |
| 7 | `systemd_notify` | integration |
| 8 | `lifecycle_events` | unit |
| — | `startup_under_2s_pi4` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
