# Tech Spec: Cloud Integrations (opt-in)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
A new collection module (`cloud`) with one poller per source; uses the encrypted key store from `01-runtime/encrypted-storage`.

## Target layout
- `crates/modules/cloud/src/lib.rs` — module, source registry, scheduler
- `crates/modules/cloud/src/providers/{aws,azure,gcp,m365,github}.rs` — one read-only poller per provider
- `crates/modules/cloud/src/normalize.rs` — records → `cloud/*` events
- `crates/modules/cloud/rules/cloud.yml` — built-in rules

## Proposed changes
### 1. Source lifecycle
Enable/test/disable, credential storage and deletion.

### 2. Pollers
Per-provider incremental polling with cursors and backoff.

### 3. Normalization and rules
Field mapping, redaction, built-in rules.

## Data and contracts
Adds event category `cloud` and the `cloud.*` field group to `event-schema.md` 1.1.0 (additive).

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `no_traffic_by_default` | integration-root |
| 2 | `readonly_credential_check` | unit |
| 3 | `poll_labeled_and_status` | unit |
| 4 | `normalize_fields` | unit |
| 5 | `builtin_rules` | unit |
| 6 | `failure_degraded_backoff` | unit |
| 7 | `disable_deletes_credential` | unit |

## Rollout / migration
None — new code, no existing data or users.
