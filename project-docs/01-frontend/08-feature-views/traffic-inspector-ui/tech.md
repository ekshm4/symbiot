# Tech Spec: Traffic Inspector View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Slice `traffic`.

## Target layout
- `app/src/features/views/traffic/` — —

## Proposed changes
### 1. Table
—

### 2. Detail
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `live_table` | component |
| 2 | `request_detail` | component |
| 3 | `footer_text` | component |
| 4 | `row_actions` | component |
| 5 | `disabled_state` | component |

## Rollout / migration
None — new code.
