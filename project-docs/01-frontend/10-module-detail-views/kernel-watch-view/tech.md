# Tech Spec: Kernel Watch

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/05-detection-modules/kernel-watch` (Wazuh audit/whodata equivalent, pure eBPF).

## Target layout
- `app/src/features/module-details/kernel/KernelWatch.tsx` — view

## Proposed changes
### 1. Grouped list
Tag groups, counts.

### 2. Watch set and filters
Plain list and filters.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `grouped_counts` | component |
| 2 | `plain_and_technical` | component |
| 3 | `watch_set_plain` | component |
| 4 | `expected_dimmed` | component |
| 5 | `filters` | component |

## Rollout / migration
None — new code, no existing data or users.
