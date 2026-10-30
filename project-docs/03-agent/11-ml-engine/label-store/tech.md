# Tech Spec: Label Store

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `ml`; labels written through `EventStore::set_training_label`; suggestions in module KV.

## Target layout
- `crates/modules/ml/src/labels.rs` — label + suggestion logic
- `crates/modules/ml/src/tools/labels.rs` — tools

## Proposed changes
### 1. Labels
—

### 2. Suggestions
—

### 3. Stats
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `human_only_labels` | unit |
| 2 | `suggestions_separate` | unit |
| 3 | `accept_suggestions` | unit |
| 4 | `false_positive_labels_normal` | unit |
| 5 | `label_stats` | unit |
| 6 | `relabel_audited` | unit |

## Rollout / migration
None — new code, no existing data or users.
