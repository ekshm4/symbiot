# Tech Spec: File Watch (file integrity)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `file_watch`. Uses `CaptureControl::watch_files` and subscribes to its own file events; baseline in its KV namespace.

## Target layout
- `crates/modules/file_watch/src/lib.rs` — Module impl + manifest
- `crates/modules/file_watch/src/baseline.rs` — path→(hash,size,mode,mtime) store
- `crates/modules/file_watch/src/diff.rs` — text diff via `similar` crate
- `crates/modules/file_watch/src/tools.rs` — tool handlers
- `crates/modules/file_watch/rules/fim.yml` — SYM-FIM-0001..0006

## Proposed changes
### 1. Manifest + interests
Glob expansion for /home/*.

### 2. Change handler
Hash queue, diff, emit.

### 3. Baseline scan
Throttled walker.

### 4. Rules
Rule YAML + fixture tests.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `default_interests_registered` | unit |
| 2 | `change_with_hashes` | unit |
| 3 | `text_diff` | unit |
| 4 | `same_content_tagged` | unit |
| 5 | `baseline_scan` | unit |
| 6 | `package_manager_tagged` | unit |
| 7 | `builtin_fim_rules` | unit |
| 8 | `add_remove_paths` | unit |
| 9 | `hash_backlog_cap` | unit |

## Rollout / migration
None — new code, no existing data or users.
