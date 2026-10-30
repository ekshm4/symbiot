# Tech Spec: Copilot (suggests only)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Draft kinds implemented as prompt + validator pairs.

## Target layout
- `app/src-tauri/src/ai/copilot/` — one file per draft kind

## Proposed changes
### 1. Draft kinds
—

### 2. Validation
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `rule_drafts_validated` | component |
| 2 | `policy_drafts_validated` | component |
| 3 | `label_suggestions` | component |
| 4 | `command_drafts` | component |
| 5 | `plan_drafts` | component |
| 6 | `no_writes` | component |

## Rollout / migration
None — new code.
