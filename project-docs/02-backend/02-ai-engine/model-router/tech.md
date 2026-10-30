# Tech Spec: Model Router

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Pure routing function + config.

## Target layout
- `app/src-tauri/src/ai/router.rs` — —

## Proposed changes
### 1. Routing
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `single_model_default` | component |
| 2 | `unavailable_role` | component |
| 3 | `allow_cloud_default_false` | component |
| 4 | `routes_persisted` | component |

## Rollout / migration
None — new code.
