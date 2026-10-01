# Tech Spec: Kill Switch (panic mode)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `kill_switch` using `symbiot-nft`; boot-time reapply hook exposed to the runtime startup (before module start) via a small function registered in the module manifest `early_start` flag — documented as a module-interface usage, no contract change (runs inside `init`).

## Target layout
- `crates/modules/kill_switch/src/rules.rs` — nft ruleset builder
- `crates/modules/kill_switch/src/state.rs` — persisted state
- `crates/modules/kill_switch/src/report.rs` — drop counters via nft counters per cgroup
- `crates/modules/kill_switch/src/lib.rs` — Module impl; re-applies in `init`

## Proposed changes
### 1. Ruleset
Allowlist resolution.

### 2. State + reapply
—

### 3. Reporting
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `engage_rules` | integration-root |
| 2 | `engage_fast_and_reports` | unit |
| 3 | `release` | unit |
| 4 | `survives_restart` | unit |
| 5 | `status_exposed` | unit |
| 6 | `operator_auto_trigger_conditions` | unit |
| 7 | `auto_release_timeout` | unit |
| 8 | `dry_run_preview` | unit |
| — | `engage_under_500ms` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
