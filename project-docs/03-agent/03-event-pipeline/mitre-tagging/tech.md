# Tech Spec: MITRE ATT&CK Tagging

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Build-time generator + tiny runtime index used by `symbiot-rules` validation.

## Target layout
- `tools/gen-mitre/` — script converting MITRE STIX JSON to compact JSON (run manually, output committed)
- `data/mitre/enterprise.json` — generated data
- `crates/symbiot-rules/src/mitre.rs` — embedded index via `include_str!`

## Proposed changes
### 1. Generator
Filter out revoked/deprecated objects.

### 2. Index + validation hook
HashMap lookups.

### 3. Tool
Registered as core tool by the pipeline.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `bundle_generated_with_version` | unit |
| 2 | `unknown_id_rejected` | unit |
| 3 | `lookup_tool` | unit |
| 4 | `attribution_present` | unit |

## Rollout / migration
None — new code, no existing data or users.
