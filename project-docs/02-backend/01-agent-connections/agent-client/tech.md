# Tech Spec: Agent Client

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Rust: tokio + rustls client; Tauri commands `agent_call`, `agent_subscribe`, events `agent:push:<id>`.

## Target layout
- `app/src-tauri/src/agents/conn.rs` — connection, codec, handshake
- `app/src-tauri/src/agents/commands.rs` — Tauri commands
- `app/src/features/connections/AgentClient.ts` — TS facade

## Proposed changes
### 1. Transport + codec
—

### 2. Request/response + timeouts
—

### 3. Subscriptions + batching
—

### 4. TS facade
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `handshake_version` | component |
| 2 | `methods_mapped` | component |
| 3 | `confirm_restricted` | unit |
| 4 | `subscription_batching` | component |
| 5 | `request_timeout` | component |
| 6 | `resume_after_reconnect` | e2e |
| 7 | `keys_stay_in_rust` | unit |

## Rollout / migration
None — new code.
