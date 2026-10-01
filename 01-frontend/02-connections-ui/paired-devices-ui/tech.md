# Tech Spec: Paired Devices

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Lives with the other connection screens; uses the pairing flow from `02-backend/01-agent-connections`.

## Target layout
- `app/src/features/connections/paired/PairedDevices.tsx` — view
- `app/src/features/connections/paired/fingerprint.ts` — grouping helper

## Proposed changes
### 1. List view
Per-Agent table.

### 2. Revoke flow
ActionUI proposal and self-revoke guard.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `list_fields` | component |
| 2 | `revoke_via_actionui` | component |
| 3 | `self_revoke_double_confirm` | component |
| 4 | `add_machine_hint` | component |
| 5 | `viewer_readonly` | component |
| 6 | `stale_hint` | unit |

## Rollout / migration
None — new code, no existing data or users.
