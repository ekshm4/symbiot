# Tech Spec: Config System

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `ConfigService`. Uses `toml_edit` to preserve user comments/formatting when writing.

## Target layout
- `crates/symbiot-runtime/src/config/mod.rs` — `ConfigServiceImpl`
- `crates/symbiot-runtime/src/config/schema.rs` — JSON Schema validation (`jsonschema` crate)
- `crates/symbiot-runtime/src/config/write.rs` — atomic write with `toml_edit`
- `crates/symbiot-runtime/src/config/defaults.rs` — core defaults from config-schema.md §1

## Proposed changes
### 1. Load + defaults
Parse file, merge defaults, per-section validation results.

### 2. Watch channels
`tokio::sync::watch` per section.

### 3. Set path
Validate → AI-forbidden check → atomic write → notify → audit.

### 4. Masking
Schema keyword `x-secret: true` fields masked on read.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `load_defaults_when_missing` | unit |
| 2 | `invalid_module_section_isolated` | unit |
| 3 | `unknown_keys_warn` | unit |
| 4 | `atomic_write` | unit |
| 5 | `reconfigure_or_restart` | unit |
| 6 | `config_change_audited` | unit |
| 7 | `config_get_masks_secrets` | unit |

## Rollout / migration
None — new code, no existing data or users.
