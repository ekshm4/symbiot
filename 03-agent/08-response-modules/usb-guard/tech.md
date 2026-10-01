# Tech Spec: USB Guard

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `usb_guard` via sysfs `authorized`/`authorized_default` attributes; keystroke-rate via `/dev/input/event*` counts (no key contents read).

## Target layout
- `crates/modules/usb_guard/src/policy.rs` — rules and matching
- `crates/modules/usb_guard/src/sysfs.rs` — authorization writes (root-path injectable)
- `crates/modules/usb_guard/src/hidrate.rs` — event-count rate meter (counts only)
- `crates/modules/usb_guard/rules/usb.yml` — rules

## Proposed changes
### 1. Policy + baseline
—

### 2. Authorization control
Fixture sysfs tree tests.

### 3. BadUSB heuristic
Counts only, never key codes.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `baseline_learned` | unit |
| 2 | `monitor_mode_alerts` | unit |
| 3 | `enforce_holds_new` | integration-root |
| 4 | `allow_deny_tools` | unit |
| 5 | `badusb_heuristic` | unit |
| 6 | `restore_on_shutdown` | unit |
| 7 | `enforce_requires_confirm` | unit |

## Rollout / migration
None — new code, no existing data or users.
