# Tech Spec: Config Check (security configuration assessment)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `config_check`; evaluator is pure and runs against a configurable root path for fixture testing.

## Target layout
- `crates/modules/config_check/src/policy.rs` — parser + validator
- `crates/modules/config_check/src/eval/` — one file per condition type
- `crates/modules/config_check/src/allowlist.rs` — read-only command allowlist
- `policies/builtin/symbiot-linux-baseline.yml` — policy (our text)
- `crates/modules/config_check/rules/config.yml` — finding → alert rules

## Proposed changes
### 1. Format + parser
—

### 2. Evaluators
Root-path aware for fixtures.

### 3. Scheduler + triggers
Subscribes to file events for read paths.

### 4. Baseline policy
Each check with fixture pass/fail tests.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `policy_format_parsed` | unit |
| 2 | `baseline_policy_content` | unit |
| 3 | `applies_to_filter` | unit |
| 4 | `finding_per_check` | unit |
| 5 | `scheduled_and_triggered` | unit |
| 6 | `score_and_trend` | unit |
| 7 | `safe_command_checks` | unit |

## Rollout / migration
None — new code, no existing data or users.
