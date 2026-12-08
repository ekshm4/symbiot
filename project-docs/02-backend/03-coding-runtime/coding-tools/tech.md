# Tech Spec: Coding Tools and Task Loop

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Coding role uses ai-runtime with a local tool set (not Agent tools) executed by this section's Rust side.

## Target layout
- `app/src-tauri/src/workspace/tools/` — one file per tool
- `app/src/features/coding/task/` — TaskView.tsx, slice.ts

## Proposed changes
### 1. Tools
—

### 2. Task loop
—

### 3. Summary
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `tool_set` | component |
| 2 | `visible_plan` | component |
| 3 | `edits_are_changesets` | component |
| 4 | `commands_sandboxed` | component |
| 5 | `package_precheck` | component |
| 6 | `plain_summary` | component |

## Rollout / migration
None — new code.
