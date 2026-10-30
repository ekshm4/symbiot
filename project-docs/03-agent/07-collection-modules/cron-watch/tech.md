# Tech Spec: Cron Watch (scheduled tasks)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `cron_watch`.

## Target layout
- `crates/modules/cron_watch/src/parse.rs` — cron syntax + plain-language renderer
- `crates/modules/cron_watch/src/timers.rs` — systemd timers via D-Bus
- `crates/modules/cron_watch/src/runs.rs` — run attribution from process events
- `crates/modules/cron_watch/rules/cron.yml` — rules

## Proposed changes
### 1. Parser
Incl. @reboot etc.

### 2. Diff
Entry-level keys.

### 3. Runs + rules
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `parse_all_sources` | unit |
| 2 | `entry_diff` | unit |
| 3 | `runs_recorded` | unit |
| 4 | `suspicious_entry_rules` | unit |
| 5 | `list_entries_plain` | unit |

## Rollout / migration
None — new code, no existing data or users.
