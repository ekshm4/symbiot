# Tech Spec: Camera and Microphone Access Log

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`media` module subscribes to capture device events; mediad forwards PipeWire registry events.

## Target layout
- `crates/modules/media/src/access.rs` — sessionization
- `crates/symbiot-mediad/src/pw_watch.rs` — PipeWire stream watcher
- `crates/modules/media/rules/media.yml` — rules

## Proposed changes
### 1. Sessions
—

### 2. PipeWire watcher
—

### 3. Rules
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `camera_sessions` | unit |
| 2 | `mic_streams_from_pipewire` | integration |
| 3 | `unusual_access_rule` | unit |
| 4 | `access_log_tool` | unit |

## Rollout / migration
None — new code, no existing data or users.
