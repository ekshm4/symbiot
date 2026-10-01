# Tech Spec: UI State Architecture (Entity-Handle)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Zustand with slice pattern; ESLint boundary rules via `eslint-plugin-boundaries`.

## Target layout
- `app/src/state/store.ts` — root store, mounting
- `app/src/state/useSelector.ts` — typed selector hook
- `app/.eslintrc boundaries config` — feature isolation rules

## Proposed changes
### 1. Store root
—

### 2. Boundaries lint
—

### 3. Render-count test utility
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `slice_registration_unique` | component |
| 2 | `selector_only_access` | unit |
| 3 | `encapsulation_type_test` | unit |
| 4 | `no_unrelated_rerenders` | component |
| 5 | `devtools_dev_only` | component |

## Rollout / migration
None — new code.
