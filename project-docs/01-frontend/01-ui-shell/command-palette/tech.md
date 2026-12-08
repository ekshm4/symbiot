# Tech Spec: Command Palette

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Palette is a shell overlay; search via a small fuzzy scorer (no heavy dependency).

## Target layout
- `app/src/shell/palette/Palette.tsx` — UI
- `app/src/shell/palette/search.ts` — scorer
- `app/src/shell/palette/SchemaForm.tsx` — JSON Schema → form
- `app/src/shell/palette/registry.ts` — CommandRegistry impl

## Proposed changes
### 1. Registry
—

### 2. Search
—

### 3. Schema forms
—

### 4. Tool routing
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `open_close_focus` | component |
| 2 | `fuzzy_search_fast` | component |
| 3 | `tools_via_actionui` | component |
| 4 | `schema_forms` | component |
| 5 | `plain_english_fallback` | component |
| 6 | `recent_commands` | component |
| 7 | `runtime_registration` | component |

## Rollout / migration
None — new code.
