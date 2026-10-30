# Tech Spec: CLI Output Design

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
A formatting layer inside the CLI crate used by every command in `commands` and `headless-confirmations`.

## Target layout
- `crates/symbiot-cli/src/output/mod.rs` — `Printer` (TTY detection, NO_COLOR, width)
- `crates/symbiot-cli/src/output/table.rs` — column sizing and truncation
- `crates/symbiot-cli/src/output/errors.rs` — error → sentence + code + "Try:" hint map
- `crates/symbiot-cli/tests/golden/` — golden output files per command

## Proposed changes
### 1. Printer and color policy
TTY and NO_COLOR handling; risk label rendering.

### 2. Tables
Width-aware layout and `--wide`.

### 3. Errors and plans
Hint map for every error code; plan rendering with confirm line.

### 4. Golden tests
Snapshot every command's plain and `--json` output.

## Data and contracts
Uses contract types unchanged; no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `status_first_line_and_length` | unit |
| 2 | `integrity_line` | unit |
| 3 | `risk_labels_without_color` | unit |
| 4 | `alert_show_layout` | unit |
| 5 | `table_truncation_wide` | unit |
| 6 | `error_hints_all_codes` | unit |
| 7 | `plan_requires_confirm` | unit |
| 8 | `json_clean` | unit |

## Rollout / migration
None — new code, no existing data or users.
