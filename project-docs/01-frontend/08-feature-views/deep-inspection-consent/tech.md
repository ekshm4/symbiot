# Tech Spec: Deep Inspection Consent

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/09-traffic-and-privacy/tls-interception`.

## Target layout
- `app/src/features/views/traffic/DeepInspectionConsent.tsx` — screen
- `app/src/features/views/traffic/StoresList.tsx` — trust store list

## Proposed changes
### 1. Disclosure
Stores list and exact copy.

### 2. Acknowledge and confirm
Checkbox gate and ActionUI proposal.

### 3. Manage and turn off
Bypass list, turn-off flow, badge hook.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `single_app_entry` | component |
| 2 | `stores_listed` | component |
| 3 | `ack_gate` | component |
| 4 | `ai_cannot_confirm` | component |
| 5 | `manage_and_turn_off` | component |
| 6 | `status_badge` | component |

## Rollout / migration
None — new code, no existing data or users.
