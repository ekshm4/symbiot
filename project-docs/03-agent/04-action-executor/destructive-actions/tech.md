# Tech Spec: Destructive Actions and Undo

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Part of executor validation and runner.

## Target layout
- `crates/symbiot-executor/src/undo.rs` — undo registry and undo-plan builder
- `crates/symbiot-executor/src/killswitch_exception.rs` — D-016 condition check (reads config + open alerts via AlertStore)

## Proposed changes
### 1. Effect monotonicity check
In validation.

### 2. Undo registry
Stored alongside step result.

### 3. Kill-switch exception
Isolated, feature-flagged by config key.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `effect_never_lowered` | unit |
| 2 | `destructive_always_confirm` | unit |
| 3 | `undo_recorded` | unit |
| 4 | `undo_creates_plan` | unit |
| 5 | `irreversible_flagged` | unit |

## Rollout / migration
None — new code, no existing data or users.
