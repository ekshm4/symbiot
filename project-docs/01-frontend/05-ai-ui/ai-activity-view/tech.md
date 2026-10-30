# Tech Spec: AI Activity View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Uses `AiService.onActivity`.

## Target layout
- `app/src/features/ai/ActivityView.tsx` — —

## Proposed changes
### 1. View
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `live_runs` | component |
| 2 | `links` | component |
| 3 | `filters` | component |

## Rollout / migration
None — new code.
