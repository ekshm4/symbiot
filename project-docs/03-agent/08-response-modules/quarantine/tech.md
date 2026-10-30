# Tech Spec: Quarantine

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `quarantine`; requires cgroup v2 (unified hierarchy); on hybrid systems isolate_process reports `MODULE_FAILED` reason.

## Target layout
- `crates/modules/quarantine/src/cgroup.rs` — cgroup creation, migration, freezer
- `crates/modules/quarantine/src/net.rs` — nft cgroupv2 rule via symbiot-nft
- `crates/modules/quarantine/src/files.rs` — store, metadata, restore
- `crates/modules/quarantine/src/state.rs` — persistence

## Proposed changes
### 1. Process isolation
—

### 2. File store
—

### 3. Persistence + reapply
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `isolate_process` | integration-root |
| 2 | `release_process` | integration-root |
| 3 | `quarantine_file` | unit |
| 4 | `restore_file` | unit |
| 5 | `purge_destructive` | unit |
| 6 | `persistence_across_restart` | unit |
| 7 | `isolate_guards` | unit |

## Rollout / migration
None — new code, no existing data or users.
