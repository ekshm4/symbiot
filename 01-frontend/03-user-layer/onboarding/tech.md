# Tech Spec: Onboarding

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Modal flow shown on first launch.

## Target layout
- `app/src/features/user-layer/onboarding/` — Onboarding.tsx, steps/

## Proposed changes
### 1. Flow
—

### 2. Checks
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `step_agent_status` | component |
| 2 | `step_mode` | component |
| 3 | `step_ai_optional` | component |
| 4 | `step_first_checks` | component |
| 5 | `skippable_once` | component |
| 6 | `hero_copy` | component |

## Rollout / migration
None — new code.
