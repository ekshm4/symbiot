# Tech Spec: Container Watch (Docker)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `container_watch` using `bollard` (Docker API client).

## Target layout
- `crates/modules/container_watch/src/events.rs` — event stream + reconnect
- `crates/modules/container_watch/src/inventory.rs` — containers/images cache
- `crates/modules/container_watch/src/tools.rs` — list/remove
- `crates/modules/container_watch/rules/containers.yml` — rules

## Proposed changes
### 1. Events
—

### 2. Inventory
—

### 3. Tools
Dry-run support for remove_images (reports what would be removed).

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `docker_events` | unit |
| 2 | `docker_missing_degraded` | unit |
| 3 | `exec_detected` | unit |
| 4 | `privileged_container` | unit |
| 5 | `list_unused_images` | unit |
| 6 | `remove_images_tool` | unit |
| 7 | `no_other_writes` | unit |

## Rollout / migration
None — new code, no existing data or users.
