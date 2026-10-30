# Tech Spec: End-to-End Tests (the prototype walkthrough)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Playwright drives the App; a disposable VM runs the real Agent as root; fixtures inject scenarios through a test-only capture source.

## Target layout
- `integration/tests/e2e/` — one file per walkthrough area
- `integration/harness/vm/` — VM provisioning (Agent as root, kernels 5.15 + 6.8)
- `integration/harness/inject.rs` — test-only capture source replaying fixtures into the real pipeline

## Proposed changes
### 1. Walkthrough suite
—

### 2. Load + safety suites
—

### 3. Budget measurement
JSON results vs thresholds.

### 4. Injection stub source
Feeds fixtures as if from the kernel; compiled only with `--cfg test_inject`.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `prototype_walkthrough` | e2e-root |
| 2 | `flood_real` | e2e-root |
| 3 | `injection_e2e` | e2e |
| 4 | `permissions_e2e` | e2e-root |
| 5 | `killswitch_e2e` | e2e-root |
| 6 | `budget_gate` | benchmark |
| 7 | `globe_flagged_e2e` | e2e-root |
| 8 | `deep_inspection_e2e` | e2e-root |
| 9 | `headless_cli_e2e` | e2e-root |

## Rollout / migration
None — new code, no existing data or users.
