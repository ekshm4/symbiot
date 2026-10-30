# Tech Spec: Threat Intel Lists

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/05-detection-modules/threat-intel` and `03-agent/03-event-pipeline/enrichment` lookups.

## Target layout
- `app/src/features/module-details/intel/ThreatIntel.tsx` — view

## Proposed changes
### 1. Lists and feeds
Tables and feed labeling.

### 2. Import, remove, lookup, allow lists
Actions and lookup box.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `lists_table` | component |
| 2 | `import_counts` | component |
| 3 | `feeds_labeled` | component |
| 4 | `remove_via_actionui` | component |
| 5 | `lookup_box` | component |
| 6 | `allow_list_edit` | component |

## Rollout / migration
None — new code, no existing data or users.
