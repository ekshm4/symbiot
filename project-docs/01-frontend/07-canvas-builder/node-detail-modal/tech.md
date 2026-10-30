# Tech Spec: Node Detail Modal

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Modal registered as `area: modal` view.

## Target layout
- `app/src/features/canvas/NodeModal.tsx` — —

## Proposed changes
### 1. Modal
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `modal_fields` | component |
| 2 | `modal_actions` | component |
| 3 | `opens_media_editors` | component |
| 4 | `esc_focus` | component |

## Rollout / migration
None — new code.
