# Tech Spec: Tool Registry

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Thin layer over `ToolRouter` with compiled validators cached per tool.

## Target layout
- `crates/symbiot-toolapi/src/registry.rs` — filtering, validation cache
- `crates/symbiot-toolapi/src/export.rs` — descriptor export

## Proposed changes
### 1. Filtering
—

### 2. Validation
`jsonschema` crate.

### 3. Export
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `list_filtered` | unit |
| 2 | `arg_validation` | unit |
| 3 | `descriptor_validation` | unit |
| 4 | `export_descriptors` | unit |
| 5 | `stable_order` | unit |

## Rollout / migration
None — new code, no existing data or users.
