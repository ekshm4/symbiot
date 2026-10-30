# Tech Spec: Audit Viewer

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Simple view.

## Target layout
- `app/src/features/actions/AuditView.tsx` — view

## Proposed changes
### 1. View + filters
—

### 2. Verify + export
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `row_format` | component |
| 2 | `filters_paging` | component |
| 3 | `verify_chain` | component |
| 4 | `read_only` | component |
| 5 | `export_json` | component |

## Rollout / migration
None — new code.
