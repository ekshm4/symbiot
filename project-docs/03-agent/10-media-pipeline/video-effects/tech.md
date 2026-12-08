# Tech Spec: Video Effects (blur / replace)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Inside mediad's frame pump.

## Target layout
- `crates/symbiot-mediad/src/effects/segment.rs` — model runner
- `crates/symbiot-mediad/src/effects/compose.rs` — mask refine + blur/replace
- `crates/symbiot-mediad/models/` — segmentation model + LICENSE + hash

## Proposed changes
### 1. Segmentation
—

### 2. Compositing
SIMD blur.

### 3. Degradation control
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `mode_switch_fast` | unit |
| 2 | `local_model_verified` | unit |
| 3 | `blur_strength_mapping` | unit |
| 4 | `replace_image` | unit |
| 5 | `graceful_degradation` | unit |
| 6 | `no_network` | unit |
| — | `blur_720p30_under_25pct_core` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
