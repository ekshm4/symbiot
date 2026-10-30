# Tech Spec: Virtual Camera

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Privileged step (modprobe) in the `media` module inside symbiotd; frame work in `symbiot-mediad` (user service) connected over `$XDG_RUNTIME_DIR/symbiot-media.sock` with a small JSON-lines protocol defined here.

## Target layout
- `crates/modules/media/src/loopback.rs` — modprobe + device discovery
- `crates/modules/media/src/relay.rs` — tool relay to mediad (per active desktop user)
- `crates/symbiot-mediad/src/camera.rs` — v4l capture via `v4l` crate
- `crates/symbiot-mediad/src/pump.rs` — ring buffer for delay, mirror, write to loopback
- `crates/symbiot-mediad/src/protocol.rs` — helper protocol: enable/disable/set_options/status

## Proposed changes
### 1. Helper protocol
JSON lines; symbiotd authenticates helper by peer uid.

### 2. Loopback control
—

### 3. Frame pump
—

## Data and contracts
Helper protocol messages are internal to this section (not a shared contract): `{op, args}` → `{ok, result|error}`.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `loopback_created` | integration-root |
| 2 | `frame_pump` | integration |
| 3 | `frame_delay_exact` | unit |
| 4 | `mirror` | unit |
| 5 | `idle_releases_camera` | integration |
| 6 | `source_loss_frame` | unit |

## Rollout / migration
None — new code, no existing data or users.
