# Tech Spec: PLAN → CONFIRM → EXECUTE

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `ActionService`; persists plans in its own tables via migrations.

## Target layout
- `crates/symbiot-executor/src/service.rs` — `ActionServiceImpl`
- `crates/symbiot-executor/src/validate.rs` — schema validation, gating
- `crates/symbiot-executor/src/run.rs` — per-plan runner task, state machine
- `crates/symbiot-executor/src/store.rs` — plans/steps tables
- `crates/symbiot-executor/src/token.rs` — `ExecToken` type gating write invokes

## Proposed changes
### 1. Validation + gating
Pure functions, exhaustively unit-tested with a matrix.

### 2. Runner
One task per running plan; resumes after Agent restart in `paused` state.

### 3. Persistence
Plans survive restart; running steps at crash become `failed` with `INTERNAL` and the plan pauses.

### 4. Exec token
Non-read invoke requires `ExecToken`.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `plan_validation` | unit |
| 2 | `gate_strictest` | unit |
| 3 | `denied_step_rejects_plan` | unit |
| 4 | `copilot_drafts_only` | unit |
| 5 | `ordered_with_waits` | unit |
| 6 | `only_humans_confirm` | unit |
| 7 | `bulk_confirm_non_destructive` | unit |
| 8 | `failure_pauses` | unit |
| 9 | `step_timeout` | unit |
| 10 | `state_changes_emitted` | unit |
| — | `gate_matrix_all_categories_actors` | unit |
| — | `restart_mid_plan_pauses` | integration |

## Rollout / migration
None — new code, no existing data or users.
