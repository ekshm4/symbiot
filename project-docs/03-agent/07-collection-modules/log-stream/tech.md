# Tech Spec: Log Stream

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `log_stream`; journald via `sd-journal` bindings (feature `systemd` crate); file tailing via inotify.

## Target layout
- `crates/modules/log_stream/src/journald.rs` — reader + cursor persistence
- `crates/modules/log_stream/src/tail.rs` — rotation-safe tailer (inode tracking)
- `crates/modules/log_stream/src/decoders/` — engine + YAML decoders written by us
- `crates/modules/log_stream/rules/auth.yml` — rules

## Proposed changes
### 1. Journald
—

### 2. Tailer
—

### 3. Decoder engine + decoders
Golden tests from fixture logs.

### 4. Rules
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `journald_follow` | unit |
| 2 | `file_rotation_safe` | unit |
| 3 | `multiline_join` | unit |
| 4 | `decoders_ship` | unit |
| 5 | `builtin_auth_rules` | unit |
| 6 | `line_cap` | unit |
| 7 | `per_source_rate_limit` | unit |

## Rollout / migration
None — new code, no existing data or users.
