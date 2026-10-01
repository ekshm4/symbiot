# Tech Spec: Explain This

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Role `explain`.

## Target layout
- `app/src-tauri/src/ai/explain.rs` — —
- `app/src/features/ai/ExplainPanel.tsx` — —

## Proposed changes
### 1. Evidence gathering
—

### 2. UI
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `three_part_answer` | component |
| 2 | `detector_attribution` | component |
| 3 | `honest_gaps` | component |
| 4 | `session_cache` | component |

## Rollout / migration
None — new code.
