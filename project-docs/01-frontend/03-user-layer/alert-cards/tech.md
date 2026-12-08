# Tech Spec: Alert Cards and Inbox

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Slice `alerts` with selectors `openAlerts`, `countsByRisk`.

## Target layout
- `app/src/features/user-layer/alerts/Inbox.tsx` — list (virtualized)
- `app/src/features/user-layer/alerts/Card.tsx` — card
- `app/src/features/user-layer/alerts/slice.ts` — state

## Proposed changes
### 1. Slice + subscription
—

### 2. Card
—

### 3. Actions wiring
—

### 4. Notifications
Tauri notification plugin.

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `inbox_sort` | component |
| 2 | `card_content` | component |
| 3 | `primary_action_via_actionui` | component |
| 4 | `explain_button` | component |
| 5 | `false_positive_with_undo` | component |
| 6 | `desktop_notification` | component |
| 7 | `empty_state` | component |
| — | `usability_script_5_alerts` | manual |

## Rollout / migration
None — new code.
