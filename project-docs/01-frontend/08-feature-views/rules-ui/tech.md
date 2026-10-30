# Tech Spec: Rules View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Canvas-mode view RULES.

## Target layout
- `app/src/features/views/rules/` — —

## Proposed changes
### 1. List
—

### 2. Editor
—

### 3. Test
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `rules_list` | component |
| 2 | `rule_editor` | component |
| 3 | `validation` | component |
| 4 | `test_rule` | component |
| 5 | `builtins_clone` | component |
| 6 | `save_enable_via_actionui` | component |

## Rollout / migration
None — new code.
