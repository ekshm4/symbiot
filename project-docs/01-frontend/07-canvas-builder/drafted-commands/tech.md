# Tech Spec: Drafted Commands

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Command parser supports the `symbiot` CLI grammar subset used by drafts.

## Target layout
- `app/src/features/canvas/drafts/` — Card.tsx, parse.ts

## Proposed changes
### 1. Parser
—

### 2. Cards
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `card_content` | component |
| 2 | `commands_map_to_tools` | component |
| 3 | `apply_via_actionui` | component |
| 4 | `footer_text` | component |

## Rollout / migration
None — new code.
