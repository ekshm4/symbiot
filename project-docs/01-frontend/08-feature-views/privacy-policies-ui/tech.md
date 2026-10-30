# Tech Spec: Privacy Policies View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
View slice `privacy`.

## Target layout
- `app/src/features/views/privacy/` — List.tsx, Editor.tsx, Preview.tsx, slice.ts

## Proposed changes
### 1. List
—

### 2. Editor
—

### 3. Preview
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `policy_list` | component |
| 2 | `policy_editor` | component |
| 3 | `rewrite_preview` | component |
| 4 | `dry_run_and_apply` | component |
| 5 | `copilot_draft_disabled` | component |
| 6 | `interception_notice` | component |
| 7 | `delete_custom_policy` | component |

## Rollout / migration
None — new code.
