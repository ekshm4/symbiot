# Tech Spec: Cloud Sources

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/07-collection-modules/cloud-integrations`.

## Target layout
- `app/src/features/settings/cloud/CloudSources.tsx` — view
- `app/src/features/settings/cloud/Wizard.tsx` — wizard

## Proposed changes
### 1. Off state and list
Explanation and table.

### 2. Wizard
Steps, test, enable.

### 3. Credential handling
Write-only fields.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `off_state_explains` | component |
| 2 | `wizard_test_then_enable` | component |
| 3 | `remove_deletes` | component |
| 4 | `status_badge` | component |
| 5 | `credential_write_only` | component |

## Rollout / migration
None — new code, no existing data or users.
