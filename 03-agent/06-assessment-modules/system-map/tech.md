# Tech Spec: System Map (inventory)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `system_map`, readers take a root path for fixture testing.

## Target layout
- `crates/modules/system_map/src/collect/` — hardware, os, net, ports, users, services (systemd D-Bus via `zbus`), kmods, packages
- `crates/modules/system_map/src/model.rs` — inventory model + diff
- `crates/modules/system_map/src/live.rs` — event-driven updates
- `crates/modules/system_map/src/owner.rs` — file→package index

## Proposed changes
### 1. Collectors
Each testable on fixture roots.

### 2. Model + diff
Stable keys per item.

### 3. Live updates
—

### 4. Tools
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `full_snapshot` | unit |
| 2 | `incremental_updates` | unit |
| 3 | `process_tree_tool` | unit |
| 4 | `owning_package_tool` | unit |
| 5 | `diff_tool` | unit |
| 6 | `state_only_on_change` | unit |

## Rollout / migration
None — new code, no existing data or users.
