# Tech Spec: Dependency Scan (project packages and supply chain)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `dependency_scan` reusing `symbiot-osv`.

## Target layout
- `crates/modules/dependency_scan/src/parsers/` — one parser per lockfile format
- `crates/modules/dependency_scan/src/typo.rs` — per-ecosystem BK-trees
- `crates/modules/dependency_scan/data/` — top package lists (names only)
- `crates/modules/dependency_scan/rules/deps.yml` — rules

## Proposed changes
### 1. Parsers
Fixture lockfiles per format.

### 2. Matching
semver/PEP 440/cargo ranges via `symbiot-osv`.

### 3. Pre-check tool
Hot index in memory.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `inputs_parsed` | unit |
| 2 | `osv_matching` | unit |
| 3 | `malicious_packages` | unit |
| 4 | `typosquat_packages` | unit |
| 5 | `precheck_tool` | unit |
| 6 | `discovery_and_rescan` | unit |

## Rollout / migration
None — new code, no existing data or users.
