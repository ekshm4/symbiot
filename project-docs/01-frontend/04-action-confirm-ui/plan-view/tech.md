# Tech Spec: Plan View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Slice `plans` keyed by agent+plan id.

## Target layout
- `app/src/features/actions/ActionUI.ts` — service
- `app/src/features/actions/PlanView.tsx` — view
- `app/src/features/actions/slice.ts` — state

## Proposed changes
### 1. Service
—

### 2. View
—

### 3. Live updates
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `propose_and_denials` | component |
| 2 | `header_content` | component |
| 3 | `step_rows` | component |
| 4 | `controls` | component |
| 5 | `copilot_adopt` | component |
| 6 | `plan_review_shown` | component |
| 7 | `completion_report` | component |
| 8 | `target_machine_shown` | component |

## Rollout / migration
None — new code.
