# Tech Spec: Containers

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/07-collection-modules/container-watch` (Wazuh docker-listener equivalent).

## Target layout
- `app/src/features/module-details/containers/Containers.tsx` — view

## Proposed changes
### 1. Inventory and events
Tables.

### 2. Cleanup
Plan through ActionUI.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `containers_table` | component |
| 2 | `exec_redacted` | component |
| 3 | `unused_images_total` | component |
| 4 | `cleanup_plan` | component |
| 5 | `no_docker_state` | component |

## Rollout / migration
None — new code, no existing data or users.
