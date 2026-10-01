# Tech Spec: Dataset Gate and Export

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Streaming export using the core `transfer.*` tools (App writes the file on the user side).

## Target layout
- `crates/modules/ml/src/dataset.rs` — health + export iterator
- `crates/modules/ml/src/features.rs` — feature extraction v1 (shared with scoring)

## Proposed changes
### 1. Health
—

### 2. Feature extraction v1
Exact order documented in code + golden test.

### 3. Export
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `dataset_health` | unit |
| 2 | `gate_enforced` | unit |
| 3 | `export_stream` | unit |
| 4 | `export_header` | unit |
| 5 | `exclude_respected` | unit |

## Rollout / migration
None — new code, no existing data or users.
