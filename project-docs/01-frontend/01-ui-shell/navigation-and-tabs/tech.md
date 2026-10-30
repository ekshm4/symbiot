# Tech Spec: Navigation and Tabs

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Reads `ViewDef`s from the feature registry at startup.

## Target layout
- `app/src/shell/registry.ts` — feature module registry (integration fills the list)
- `app/src/shell/Navigator.ts` — service impl
- `app/src/shell/Tabs.tsx` — tab strip
- `app/src/shell/JumpMenu.tsx` — menu

## Proposed changes
### 1. Registry
—

### 2. Navigator
—

### 3. Tabs + shortcuts
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `registry_tabs` | component |
| 2 | `keyboard_switching` | component |
| 3 | `canvas_modes` | component |
| 4 | `jump_menu` | component |
| 5 | `navigator_history` | component |
| 6 | `unknown_view_safe` | component |

## Rollout / migration
None — new code.
