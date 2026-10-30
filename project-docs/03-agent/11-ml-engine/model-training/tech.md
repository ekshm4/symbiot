# Tech Spec: Model Training

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`symbiot-iforest`: standard isolation forest (Liu et al.) implemented by us, anomaly score normalized to the prototype's convention (negative = more anomalous, like scikit-learn's `score_samples` offset).

## Target layout
- `crates/symbiot-iforest/src/` — tree build, path length, scoring, serialization (bincode + version header)
- `crates/modules/ml/src/train.rs` — job runner

## Proposed changes
### 1. iForest library
Property tests vs reference expectations.

### 2. Job runner
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `single_training_job` | unit |
| 2 | `threshold_from_labels` | unit |
| 3 | `progress_events` | unit |
| 4 | `saved_inactive` | unit |
| 5 | `cancel_training` | unit |
| 6 | `deterministic_seed` | unit |
| — | `train_10k_under_60s` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
