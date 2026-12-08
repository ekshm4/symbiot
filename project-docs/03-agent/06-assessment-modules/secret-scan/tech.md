# Tech Spec: Secret Scan (exposed credentials)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `secret_scan`; git via `gix` (pure Rust).

## Target layout
- `crates/modules/secret_scan/src/detectors/` — one file per detector family + tests with fake-format samples
- `crates/modules/secret_scan/src/walk.rs` — filesystem walker with excludes
- `crates/modules/secret_scan/src/git.rs` — history walk, blob dedup
- `crates/modules/secret_scan/src/perms.rs` — permission checks
- `crates/modules/secret_scan/src/hook.rs` — pre-commit hook script installer
- `crates/modules/secret_scan/rules/secrets.yml` — rules

## Proposed changes
### 1. Detectors
RegexSet + entropy + keyword proximity.

### 2. Walkers
FS and git with blob-hash cache.

### 3. Permissions + fix tool
chmod 600 with undo.

### 4. Hook installer
Writes `.git/hooks/pre-commit` calling `symbiot secrets check --staged`.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `detector_set` | unit |
| 2 | `finding_without_value` | unit |
| 3 | `permission_exposure` | unit |
| 4 | `git_history_scan` | unit |
| 5 | `fingerprint_dedup` | unit |
| 6 | `default_scope` | unit |
| 7 | `live_rescan` | unit |
| 8 | `suppress_by_fingerprint` | unit |

## Rollout / migration
None — new code, no existing data or users.
