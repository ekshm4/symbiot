# Tech Spec: Anomaly Scoring

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module subscribes to relevant categories; uses the same feature extractor as export.

## Target layout
- `crates/modules/ml/src/score.rs` — online scoring
- `crates/modules/ml/rules/ml.yml` — SYM-ML-0001

## Proposed changes
### 1. Online features
—

### 2. Scorer
—

### 3. Rule + fixtures
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `scoring_emits_selectively` | unit |
| 2 | `ml_rule_ships` | unit |
| 3 | `alert_text` | unit |
| 4 | `bounded_state` | unit |
| 5 | `skip_conditions` | unit |

## Rollout / migration
None — new code, no existing data or users.
