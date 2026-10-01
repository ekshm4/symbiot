# Tech Spec: Execution Profiles

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Profiles stored in executor KV; gate computation reads the active profile snapshot.

## Target layout
- `crates/symbiot-executor/src/profiles.rs` — built-ins, custom store, validation

## Proposed changes
### 1. Built-in table
Const table mirroring action-schema §5 with a test asserting equality to the contract table.

### 2. Custom profiles
Clone/edit/delete with validation.

### 3. Re-evaluation hook
Notify runners on change.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `builtins_immutable` | unit |
| 2 | `default_profile` | unit |
| 3 | `custom_auto_restricted` | unit |
| 4 | `reevaluate_pending_steps` | unit |
| 5 | `active_profile_in_status` | unit |
| 6 | `ai_cannot_change_profiles` | unit |

## Rollout / migration
None — new code, no existing data or users.
