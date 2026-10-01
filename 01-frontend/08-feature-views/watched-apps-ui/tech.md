# Tech Spec: Watched Apps

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Part of the Deep Inspection Console alongside `traffic-inspector-ui`, `privacy-policies-ui`, `deep-inspection-consent` and `doh-settings-ui`.

## Target layout
- `app/src/features/views/traffic/WatchedApps.tsx` — view
- `app/src/features/views/traffic/appState.ts` — state merge

## Proposed changes
### 1. Merged app list
Join `traffic.list_apps` with rollup.

### 2. Actions and routing
ActionUI proposals and navigation.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `list_states` | component |
| 2 | `watch_explains` | component |
| 3 | `stop_watching` | component |
| 4 | `deep_goes_to_consent` | component |
| 5 | `row_opens_traffic` | component |
| 6 | `proxy_failed_row` | component |
| 7 | `quic_note` | component |

## Rollout / migration
None — new code, no existing data or users.
