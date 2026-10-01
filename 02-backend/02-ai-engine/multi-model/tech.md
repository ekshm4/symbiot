# Tech Spec: Multi-Model Modes

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Router modes in Rust.

## Target layout
- `app/src-tauri/src/ai/multi.rs` — —
- `app/src/features/ai/Compare.tsx` — side-by-side UI

## Proposed changes
### 1. Fallback
—

### 2. Compare
—

### 3. Review
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `fallback_order` | component |
| 2 | `parallel_compare_pick` | component |
| 3 | `plan_review_attached` | component |
| 4 | `fallback_respects_privacy` | component |

## Rollout / migration
None — new code.
