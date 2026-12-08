# Tech Spec: Operator (acts through tools)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
UI over ai-runtime.

## Target layout
- `app/src/features/ai/OperatorPanel.tsx` — —

## Proposed changes
### 1. Panel
—

### 2. Tool lines
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `operator_panel` | component |
| 2 | `read_tool_lines` | component |
| 3 | `plan_proposed_and_waits` | component |
| 4 | `handles_denials` | component |
| 5 | `result_report` | component |
| 6 | `remote_disabled_message` | component |

## Rollout / migration
None — new code.
