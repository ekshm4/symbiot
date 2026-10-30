# Tech Spec: Multi-Agent Tests

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Two extra VMs (aarch64 + x86_64) act as remote Agents; the App runs on the host.

## Target layout
- `integration/harness/vm/multi/` — 3-node topology
- `integration/tests/multi/` — pairing, projects, resilience

## Proposed changes
### 1. Topology
—

### 2. Pairing + roles
—

### 3. Aggregation + resilience
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `real_pairing` | e2e-root |
| 2 | `three_agents` | e2e-root |
| 3 | `aggregation_and_scoping` | e2e |
| 4 | `plan_targets_one_agent` | e2e |
| 5 | `one_drops_others_survive` | e2e |
| 6 | `remote_roles_e2e` | e2e |

## Rollout / migration
None — new code, no existing data or users.
