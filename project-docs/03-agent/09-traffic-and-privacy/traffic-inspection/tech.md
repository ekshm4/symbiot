# Tech Spec: Traffic Inspection

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Proxy emits events through the module's `ctx.emit`; headers go through the Redactor.

## Target layout
- `crates/modules/traffic/src/inspect.rs` — event building
- `crates/modules/traffic/src/query.rs` — request detail from stored events

## Proposed changes
### 1. Event builder
—

### 2. Detail tool
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `request_events` | unit |
| 2 | `passthrough_events` | unit |
| 3 | `request_detail_tool` | unit |
| 4 | `no_bodies` | unit |
| 5 | `raw_sockets_not_duplicated` | unit |

## Rollout / migration
None — new code, no existing data or users.
