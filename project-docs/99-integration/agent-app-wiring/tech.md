# Tech Spec: Agent and App Wiring

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
This is the composition root for both products. It only constructs and registers; all logic lives in the sections.

## Target layout
- `crates/symbiotd/src/registry.rs` — one line per module (owned here)
- `app/src/shell/registry.ts` — one entry per feature module (owned here)
- `integration/compose/` — scripts to build+run Agent and App together
- `integration/tests/boundary/` — schema conformance harness

## Proposed changes
### 1. Agent registry
Construct each module; wire ModuleContext.

### 2. App registry
List FeatureModules; mount.

### 3. Boundary conformance
Tap the socket, validate against generated schemas.

### 4. Dangling-tool check
Cross-reference SECTION.md tool lists with the live registry.

## Data and contracts
Uses the JSON Schemas generated from `00-foundation/contracts` (the same ones the mocks validate against).

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `agent_assembles` | integration-root |
| 2 | `app_assembles` | e2e |
| 3 | `boundary_conformance` | e2e |
| 4 | `no_dangling_tools` | e2e |
| 5 | `cold_system_start` | integration-root |
| 6 | `partial_failure_visible` | unit |

## Rollout / migration
None — new code, no existing data or users.
