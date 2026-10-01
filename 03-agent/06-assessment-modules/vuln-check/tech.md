# Tech Spec: Vuln Check (known vulnerabilities in installed software)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `vuln_check` using shared crate `symbiot-osv` (OSV JSON parsing, range evaluation).

## Target layout
- `crates/symbiot-osv/src/` — OSV schema types, range evaluation, index by package name
- `crates/modules/vuln_check/src/versions/` — dpkg, rpm, pacman comparators
- `crates/modules/vuln_check/src/lib.rs` — Module impl
- `crates/modules/vuln_check/rules/vuln.yml` — rules

## Proposed changes
### 1. OSV reader
Stream zip, build compact index.

### 2. Comparators
Exhaustive tests from each ecosystem's documented examples.

### 3. Matcher + findings
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `db_import_offline` | unit |
| 2 | `distro_version_compare` | unit |
| 3 | `finding_emitted` | unit |
| 4 | `unsupported_distro_degraded` | unit |
| 5 | `reevaluation_triggers` | unit |
| 6 | `grouped_alerts` | unit |
| 7 | `summary_tool` | unit |

## Rollout / migration
None — new code, no existing data or users.
