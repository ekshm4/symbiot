# Tech Spec: File Changes

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/05-detection-modules/file-watch` (Wazuh FIM equivalent).

## Target layout
- `app/src/features/module-details/files/FileChanges.tsx` — view
- `app/src/features/module-details/files/WatchedPaths.tsx` — paths panel

## Proposed changes
### 1. Timeline and detail
Query, filter, diff.

### 2. Paths and scan
Path management and baseline scan.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `timeline_fields` | component |
| 2 | `diff_or_reason` | component |
| 3 | `paths_add_remove_rules` | component |
| 4 | `baseline_counts` | component |
| 5 | `filters_default_hide_pm` | component |

## Rollout / migration
None — new code, no existing data or users.
