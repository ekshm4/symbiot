# Tech Spec: Details View (technical truth)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Shared panel reused by event stream and feature views via a command `open-details`.

## Target layout
- `app/src/features/user-layer/details/DetailsPanel.tsx` — panel
- `app/src/features/user-layer/details/FieldTree.tsx` — tree

## Proposed changes
### 1. Panel
—

### 2. Field tree
—

### 3. Lineage
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `detector_and_mitre` | component |
| 2 | `field_tree_with_redactions` | component |
| 3 | `evidence_list` | component |
| 4 | `lineage_chain` | component |
| 5 | `copy_json` | component |
| 6 | `pro_default_expanded` | component |

## Rollout / migration
None — new code.
