# Tech Spec: Risk Levels

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Selectors on the alerts slice.

## Target layout
- `app/src/features/user-layer/risk/` — OverallStatus.tsx, selectors

## Proposed changes
### 1. Selectors
—

### 2. OverallStatus
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `mapping_exact` | unit |
| 2 | `overall_line` | component |
| 3 | `text_always_present` | component |
| 4 | `live_counts` | component |

## Rollout / migration
None — new code.
