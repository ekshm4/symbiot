# Tech Spec: CLI Commands

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`clap` derive CLI; a small socket client built on `symbiot-contracts` types (the MCP bridge in 03-agent/12 has its own client).

## Target layout
- `crates/symbiot-cli/src/main.rs` — command tree
- `crates/symbiot-cli/src/client.rs` — socket client
- `crates/symbiot-cli/src/render/` — plain renderers per object type
- `crates/symbiot-cli/src/cmd/` — one file per command group

## Proposed changes
### 1. Client
—

### 2. Renderers
Golden-output tests.

### 3. Commands
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `status_command` | unit |
| 2 | `events_tail` | unit |
| 3 | `alerts_commands` | unit |
| 4 | `scan_commands` | unit |
| 5 | `prototype_commands` | unit |
| 6 | `generic_tools` | unit |
| 7 | `shortcuts` | unit |
| 8 | `json_and_exit_codes` | unit |
| 9 | `friendly_connection_errors` | unit |

## Rollout / migration
None — new code, no existing data or users.
