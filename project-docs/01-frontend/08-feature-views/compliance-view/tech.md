# Tech Spec: Compliance View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/06-assessment-modules/compliance-mapping`.

## Target layout
- `app/src/features/views/compliance/ComplianceView.tsx` — view
- `app/src/features/views/compliance/ControlTable.tsx` — table

## Proposed changes
### 1. Report view
Picker, headline, table.

### 2. Evidence and export
Finding links, save dialog.

### 3. Module off state
Explain and enable.

## Data and contracts
Uses the `ComplianceReport` type generated from contracts.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `headline_and_scope` | component |
| 2 | `status_chips_text` | component |
| 3 | `evidence_links` | component |
| 4 | `export_saves` | e2e |
| 5 | `not_covered_visible` | component |
| 6 | `module_off_state` | component |

## Rollout / migration
None — new code, no existing data or users.
