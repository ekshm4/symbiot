# Tech Spec: Audio Routing

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
mediad uses `pipewire` crate (libpipewire bindings) to create a filter node.

## Target layout
- `crates/symbiot-mediad/src/audio/node.rs` — filter node creation
- `crates/symbiot-mediad/src/audio/dsp.rs` — gain + denoise
- `crates/symbiot-mediad/src/audio/routing.rs` — links

## Proposed changes
### 1. Node
—

### 2. DSP
—

### 3. Routing
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `virtual_mic_created` | integration |
| 2 | `gain_range` | unit |
| 3 | `noise_suppression_toggle` | unit |
| 4 | `routing_and_monitor` | unit |
| 5 | `audio_latency` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
