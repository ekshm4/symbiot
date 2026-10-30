# Tech Spec: Workspaces

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Rust side owns file access for the agent; webview gets tree listings only.

## Target layout
- `app/src-tauri/src/workspace/` — model.rs, ignore.rs (via `ignore` crate), access.rs

## Proposed changes
### 1. Model
—

### 2. Access guard
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `default_denies` | component |
| 2 | `deny_enforced` | component |
| 3 | `ignores` | component |
| 4 | `panel_info` | component |
| 5 | `report_to_agent` | component |

## Rollout / migration
None — new code.
