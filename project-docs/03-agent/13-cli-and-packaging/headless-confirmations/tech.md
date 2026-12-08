# Tech Spec: Headless Confirmations

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Uses `actions.*` methods; TTY detection via `is-terminal`.

## Target layout
- `crates/symbiot-cli/src/cmd/plans.rs` — plans, confirm, cancel, undo

## Proposed changes
### 1. Listing
—

### 2. Interactive flow
—

### 3. Scripted flags
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `plans_list` | unit |
| 2 | `interactive_confirm` | unit |
| 3 | `scripted_confirm_limits` | unit |
| 4 | `human_channel` | unit |
| 5 | `cancel_and_undo` | unit |

## Rollout / migration
None — new code, no existing data or users.
