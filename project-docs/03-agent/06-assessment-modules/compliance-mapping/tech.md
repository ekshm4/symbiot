# Tech Spec: Compliance Mapping (single machine)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
A new module (`compliance`) that reads findings through `EventStore` and the assessment modules' result tools; no capture of its own.

## Target layout
- `crates/modules/compliance/src/lib.rs` — module implementing `module-interface`
- `crates/modules/compliance/src/mapping.rs` — YAML schema, validation, loader
- `crates/modules/compliance/src/report.rs` — `report(framework) -> ComplianceReport`, export
- `crates/modules/compliance/mappings/*.yml` — shipped mappings

## Proposed changes
### 1. Mapping format and loader
Schema: framework id, version, controls[{id, summary, checks[]}].

### 2. Report engine
Status per control from latest check results; evidence list.

### 3. Change detection and export
Debounced recompute, change events, JSON/Markdown export.

## Data and contracts
Adds `ComplianceReport` tool result type to `crates/symbiot-contracts`; no event-schema change beyond the tag.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `mapping_validation` | unit |
| 2 | `shipped_mappings_load` | unit |
| 3 | `status_rules` | unit |
| 4 | `scope_line_present` | unit |
| 5 | `recompute_on_change` | unit |
| 6 | `export_formats` | unit |

## Rollout / migration
None — new code, no existing data or users.
