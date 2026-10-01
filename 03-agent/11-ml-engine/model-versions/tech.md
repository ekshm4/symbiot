# Tech Spec: Model Versions

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Models under `/var/lib/symbiot/models/<tag>/` (encrypted blobs).

## Target layout
- `crates/modules/ml/src/models.rs` — registry + activation swap (`ArcSwap`)

## Proposed changes
### 1. Registry
—

### 2. Atomic swap
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `list_models` | unit |
| 2 | `activate_confirmed` | unit |
| 3 | `single_active_atomic` | unit |
| 4 | `delete_guarded` | unit |
| 5 | `no_active_model_state` | unit |

## Rollout / migration
None — new code, no existing data or users.
