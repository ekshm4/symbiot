# Tech Spec: MCP Bridge (opt-in)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`symbiot-mcp` crate implementing MCP server (stdio transport, JSON-RPC) using the official Rust MCP SDK if suitable at build time, else a minimal implementation of `initialize`, `tools/list`, `tools/call`.

## Target layout
- `crates/symbiot-mcp/src/server.rs` — MCP handlers
- `crates/symbiot-mcp/src/map.rs` — tool mapping, plan creation for writes

## Proposed changes
### 1. Server
—

### 2. Mapping
—

### 3. Write → plan
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `disabled_by_default` | unit |
| 2 | `tool_mapping` | unit |
| 3 | `writes_become_plans` | unit |
| 4 | `results_marked_untrusted` | unit |
| 5 | `mcp_audited` | unit |

## Rollout / migration
None — new code, no existing data or users.
