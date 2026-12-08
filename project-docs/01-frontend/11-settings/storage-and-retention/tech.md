# Tech Spec: Storage and Retention

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/01-runtime/encrypted-storage` retention and `02-backend/04-local-app-data`.

## Target layout
- `app/src/features/settings/storage/Storage.tsx` — view

## Proposed changes
### 1. Agent storage
Usage and retention form.

### 2. App local data
Sizes and clear.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `usage_display` | component |
| 2 | `retention_form_rules` | component |
| 3 | `disk_full_banner` | component |
| 4 | `local_data_clear` | component |
| 5 | `explanation_text` | component |

## Rollout / migration
None — new code, no existing data or users.
