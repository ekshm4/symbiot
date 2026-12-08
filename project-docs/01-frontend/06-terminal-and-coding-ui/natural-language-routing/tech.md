# Tech Spec: Natural-Language Routing

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Heuristic classifier with a word list; PATH cache refreshed on focus.

## Target layout
- `app/src/features/coding/routing/classify.ts` — —

## Proposed changes
### 1. Classifier
≥ 200 labeled examples in tests.

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `command_detection` | unit |
| 2 | `ai_routing_hint` | component |
| 3 | `overrides` | component |
| 4 | `no_ai_safe` | component |
| 5 | `fast_local` | unit |

## Rollout / migration
None — new code.
