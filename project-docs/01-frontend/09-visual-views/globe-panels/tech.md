# Tech Spec: Globe Panels (Endpoints, Processes, Detail)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Side panel of the Globe; reads the Globe slice's selection selector and the rollup/destination channels.

## Target layout
- `app/src/features/visual/globe/panels/Endpoints.tsx` — endpoints tab
- `app/src/features/visual/globe/panels/Processes.tsx` — processes tab
- `app/src/features/visual/globe/panels/Detail.tsx` — detail with actions and HopChain

## Proposed changes
### 1. Tabs
Endpoints and Processes with filters.

### 2. Detail
Why flagged, actions.

### 3. Hop chain
Rendered only from measured routes.

## Data and contracts
Uses `DestinationRecord`, `ProcessRollup` and `Route` types generated from the rebuild's contract additions.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `tabs_follow_filter` | component |
| 2 | `endpoint_rows_format` | component |
| 3 | `processes_filter` | component |
| 4 | `why_flagged_sentence` | component |
| 5 | `detail_actions` | component |
| 6 | `hop_chain_only_if_measured` | component |
| 7 | `route_off_line` | component |

## Rollout / migration
None — new code, no existing data or users.
