# Tech Spec: Execution Profiles

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/04-action-executor/execution-profiles`.

## Target layout
- `app/src/features/settings/profiles/Profiles.tsx` — view
- `app/src/features/settings/profiles/Editor.tsx` — custom editor

## Proposed changes
### 1. Profiles view
Header, built-ins.

### 2. Custom editor
Guard rails and save.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `builtin_readonly` | component |
| 2 | `switch_profile` | component |
| 3 | `auto_guard` | unit |
| 4 | `delete_custom` | component |
| 5 | `ai_no_controls` | component |

## Rollout / migration
None — new code, no existing data or users.
