# Tech Spec: Design System Components

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Plain CSS modules with CSS variables; no UI framework dependency.

## Target layout
- `app/src/ui/<Component>/` — component, styles, stories, tests
- `app/src/theme/tokens.css` — generated from design-tokens.md
- `app/.storybook/` — config
- `app/eslint-rules/no-raw-colors.js` — lint rule

## Proposed changes
### 1. Tokens CSS
—

### 2. Primitives (Button, Toggle, Slider, Tabs…)
—

### 3. Composites (AlertCard shell, PlanView shell, TerminalBlock shell, DataTable)
Shells only; features fill data.

### 4. Stories + visual tests
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `all_components_exist` | component |
| 2 | `tokens_only_lint` | unit |
| 3 | `focus_visible` | component |
| 4 | `icon_labels_required` | unit |
| 5 | `stories_visual` | visual |
| 6 | `reduced_motion` | component |

## Rollout / migration
None — new code.
