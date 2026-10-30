# Tech Spec: River

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Canvas 2D renderer.

## Target layout
- `app/src/features/visual/river/` — —

## Proposed changes
### 1. Renderer
—

### 2. Aggregation
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `lanes` | component |
| 2 | `marks_and_glow` | component |
| 3 | `window_selector` | component |
| 4 | `hover_click` | component |
| 5 | `flood_density` | component |

## Rollout / migration
None — new code.
