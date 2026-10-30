# Tech Spec: Sandbox for Agent-Run Commands

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Rust builds bwrap argv; tests run inside CI with bwrap installed.

## Target layout
- `app/src-tauri/src/sandbox/bwrap.rs` — —

## Proposed changes
### 1. Profile builder
—

### 2. Detection + fallback
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `bwrap_profile` | e2e |
| 2 | `network_toggle` | component |
| 3 | `bwrap_missing` | component |
| 4 | `run_on_host_labeled` | component |
| 5 | `no_agent_socket` | e2e |

## Rollout / migration
None — new code.
