# Tech Spec: Route Probing

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/03-event-pipeline/hop-path-routes`.

## Target layout
- `app/src/features/settings/routes/RouteProbing.tsx` — view

## Proposed changes
### 1. Status and explanation
Read status; copy.

### 2. Switch and settings
ActionUI proposal; limits.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `status_display` | component |
| 2 | `explanation_before_switch` | component |
| 3 | `human_only_switch` | component |
| 4 | `advanced_limits` | unit |
| 5 | `status_badge_link` | component |

## Rollout / migration
None — new code, no existing data or users.
