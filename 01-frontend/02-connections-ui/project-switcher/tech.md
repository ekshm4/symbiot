# Tech Spec: Project Switcher

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Directory state as a slice `connections` with selectors.

## Target layout
- `app/src/features/connections/directory.ts` — AgentDirectory impl
- `app/src/features/connections/ProjectSwitcher.tsx` — UI

## Proposed changes
### 1. Directory
—

### 2. Aggregation helpers
merge + tag by agent id

### 3. UI
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `switcher_list` | component |
| 2 | `active_and_aggregate` | component |
| 3 | `plans_single_agent` | component |
| 4 | `project_crud` | component |
| 5 | `selection_persists` | component |

## Rollout / migration
None — new code.
