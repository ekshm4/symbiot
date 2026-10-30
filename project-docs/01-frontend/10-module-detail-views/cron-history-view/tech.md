# Tech Spec: Scheduled Tasks

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/07-collection-modules/cron-watch`.

## Target layout
- `app/src/features/module-details/cron/ScheduledTasks.tsx` — view

## Proposed changes
### 1. Entries and diffs
Table and diff view.

### 2. History and flags
Runs and alert links.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `plain_schedule` | component |
| 2 | `change_diffs` | component |
| 3 | `run_history` | component |
| 4 | `flagged_links` | component |
| 5 | `filters` | component |

## Rollout / migration
None — new code, no existing data or users.
