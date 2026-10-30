# Tech Spec: Release Checklist and Docs

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Docs and process, not code.

## Target layout
- `RELEASE.md` — checklist + gates
- `docs/user/` — install, alerts, machines, ai, privacy
- `integration/tests/licenses/` — license + attribution checks
- `CHANGELOG.md` — —

## Proposed changes
### 1. Checklist + gates
Some gates automated (decision status, license scan), some manual.

### 2. User docs
—

### 3. License/attribution checks
cargo-deny + a bundled-data manifest.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `release_gate_checklist` | unit |
| 2 | `license_and_cleanroom_report` | unit |
| 3 | `attribution_present` | unit |
| 4 | `manual_review_recorded` | manual |
| 5 | `user_docs_present` | unit |
| 6 | `known_limitations` | unit |

## Rollout / migration
None — new code, no existing data or users.
