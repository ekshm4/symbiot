# Tech Spec: System Inventory

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/06-assessment-modules/system-map`; the process tree itself stays in `09-visual-views/services-tree`.

## Target layout
- `app/src/features/module-details/inventory/Inventory.tsx` — tabs
- `app/src/features/module-details/inventory/Diff.tsx` — what changed

## Proposed changes
### 1. Inventory tabs
Category tables and search.

### 2. Ports and packages
Exposure marks, owner lookup, vuln links.

### 3. Diff
Time picker and change list.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `inventory_tabs` | component |
| 2 | `ports_exposure` | component |
| 3 | `packages_owner_lookup` | component |
| 4 | `diff_since` | component |
| 5 | `search_filters` | component |

## Rollout / migration
None — new code, no existing data or users.
