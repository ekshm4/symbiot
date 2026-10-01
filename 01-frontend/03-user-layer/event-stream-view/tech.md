# Tech Spec: Event Stream and Pipeline View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Virtualized list; ring buffer in slice.

## Target layout
- `app/src/features/user-layer/stream/` — StreamView.tsx, slice.ts, filters.ts

## Proposed changes
### 1. Ring buffer slice
—

### 2. Filters
—

### 3. View
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `paced_stream` | component |
| 2 | `header_counts` | component |
| 3 | `filters_to_conditions` | component |
| 4 | `view_pause_buffer` | component |
| 5 | `dropped_shown` | component |
| 6 | `row_details` | component |
| — | `render_1000_eps_no_jank` | e2e |

## Rollout / migration
None — new code.
