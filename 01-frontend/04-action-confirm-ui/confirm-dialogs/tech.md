# Tech Spec: Confirm Dialogs

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Only module importing `AgentClient.confirm` (lint rule).

## Target layout
- `app/src/features/actions/ConfirmDialog.tsx` — dialog
- `app/src/features/actions/Provenance.tsx` — AI reasoning + data citations

## Proposed changes
### 1. Dialog
—

### 2. Preview
—

### 3. Provenance
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `dialog_content` | component |
| 2 | `destructive_deliberate` | component |
| 3 | `preview_button` | component |
| 4 | `ai_provenance` | component |
| 5 | `bulk_safe_only` | component |
| 6 | `simple_mode_diff_text` | component |

## Rollout / migration
None — new code.
