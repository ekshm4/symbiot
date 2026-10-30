# Tech Spec: Services Tree

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Virtualized tree.

## Target layout
- `app/src/features/visual/services/` — —

## Proposed changes
### 1. Tree
—

### 2. Flags
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `tree_content` | component |
| 2 | `flags` | component |
| 3 | `quarantine_action` | component |
| 4 | `footer_text` | component |
| 5 | `refresh_rate` | component |
| 6 | `network_subline` | component |
| 7 | `row_menu_actions` | component |

## Rollout / migration
None — new code.
