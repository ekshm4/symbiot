# Tech Spec: Node Graph

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`@xyflow/react`; slice `canvas` with selectors for other sections (e.g. node badges).

## Target layout
- `app/src/features/canvas/Graph.tsx` — —
- `app/src/features/canvas/slice.ts` — —
- `app/src/features/canvas/activity.ts` — event→edge mapping

## Proposed changes
### 1. Graph + layout
—

### 2. Activity mapping
—

### 3. Persistence
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `default_nodes` | component |
| 2 | `edge_activity` | component |
| 3 | `pan_zoom_delete` | component |
| 4 | `layout_persisted` | component |
| 5 | `hint_line` | component |
| 6 | `node_summary` | component |

## Rollout / migration
None — new code.
