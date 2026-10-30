# Tech Spec: Plain Summaries

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Pure TS helpers + desktop-entry name map fetched once from the Rust side (reads `.desktop` files).

## Target layout
- `app/src/features/user-layer/plain/format.ts` — helpers
- `app/src-tauri/src/desktop_entries.rs` — exec → app name map (read-only)

## Proposed changes
### 1. Helpers
—

### 2. Desktop entries
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `friendly_process_names` | component |
| 2 | `friendly_destinations` | component |
| 3 | `relative_times` | component |
| 4 | `unknown_fallbacks` | component |
| 5 | `helpers_pure` | unit |

## Rollout / migration
None — new code.
