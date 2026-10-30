# Tech Spec: Node Linking

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Compatibility table as data.

## Target layout
- `app/src/features/canvas/linking/` — —

## Proposed changes
### 1. Compat table
—

### 2. Drag UX
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `connecting_banner` | component |
| 2 | `compat_feedback` | component |
| 3 | `link_creates_draft` | component |
| 4 | `link_established_banner` | component |

## Rollout / migration
None — new code.
