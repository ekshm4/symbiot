# Tech Spec: Dry Run

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Flag through validation and runner; FakeToolRouter checks.

## Target layout
- `crates/symbiot-executor/src/dryrun.rs` — dry-run runner mode

## Proposed changes
### 1. Mode flag
Plan-level flag passed to each ToolCall.

### 2. Reporting
Aggregate per-step preview.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `plan_dry_run_no_confirm` | unit |
| 2 | `not_previewable_reported` | unit |
| 3 | `no_side_effects` | unit |
| 4 | `dry_run_marked` | unit |

## Rollout / migration
None — new code, no existing data or users.
