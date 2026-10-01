# Tech Spec: Connection Health

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Inside the Rust connection task.

## Target layout
- `app/src-tauri/src/agents/health.rs` — ping, backoff
- `app/src/features/connections/StaleOverlay.tsx` — overlay

## Proposed changes
### 1. Keepalive + backoff
—

### 2. Overlay
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `keepalive` | component |
| 2 | `backoff_schedule` | unit |
| 3 | `stale_overlay` | component |
| 4 | `rtt_exposed` | component |
| 5 | `transition_toasts` | component |

## Rollout / migration
None — new code.
