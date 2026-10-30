# Tech Spec: Log Sources

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/07-collection-modules/log-stream` (Wazuh logcollector equivalent).

## Target layout
- `app/src/features/module-details/logs/LogSources.tsx` — view
- `app/src/features/module-details/logs/DecoderTester.tsx` — tester

## Proposed changes
### 1. Sources
Table, add/remove.

### 2. Tester and auth summary
Decoder test, auth panel with block.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `sources_table` | component |
| 2 | `add_remove_file` | component |
| 3 | `decoder_tester_data_only` | component |
| 4 | `auth_summary_block` | component |
| 5 | `rate_limit_note` | component |

## Rollout / migration
None — new code, no existing data or users.
