# Tech Spec: Blocks and Quarantine Vault

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/08-response-modules/response` and `quarantine` (Wazuh active-response equivalent, always confirmed).

## Target layout
- `app/src/features/module-details/response/Vault.tsx` — tabs
- `app/src/features/module-details/response/TakeAction.tsx` — manual action forms

## Proposed changes
### 1. Blocks and accounts
Tables with undo.

### 2. Quarantine
Vault with release/restore/purge.

### 3. History and manual actions
Audit view and forms.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `blocks_unblock` | component |
| 2 | `locked_accounts_unlock` | component |
| 3 | `quarantine_actions` | component |
| 4 | `store_usage` | component |
| 5 | `history_from_audit` | component |
| 6 | `manual_actions_refusals` | component |

## Rollout / migration
None — new code, no existing data or users.
