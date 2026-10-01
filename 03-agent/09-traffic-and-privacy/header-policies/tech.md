# Tech Spec: Header Policies

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Policy engine is a pure function over (request/response headers, context) for testability.

## Target layout
- `crates/symbiot-proxy/src/policy/` — parse, match, apply
- `crates/modules/traffic/src/policies.rs` — storage + tools
- `crates/modules/traffic/policies/` — whatsapp.yml, chrome.yml, system-telemetry.yml (disabled)

## Proposed changes
### 1. Parser/validator
—

### 2. Engine
Golden tests incl. prototype sample.

### 3. Tools
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `policies_loaded_validated` | unit |
| 2 | `rules_applied_in_order` | unit |
| 3 | `dry_run_mode` | unit |
| 4 | `preview_tool` | unit |
| 5 | `ai_policies_disabled` | unit |
| 6 | `needs_interception_reported` | unit |
| 7 | `builtins_disabled` | unit |

## Rollout / migration
None — new code, no existing data or users.
