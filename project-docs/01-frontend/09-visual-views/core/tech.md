# Tech Spec: Core

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
SVG diagram.

## Target layout
- `app/src/features/visual/core/` — —

## Proposed changes
### 1. Diagram
—

### 2. Pill panel
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `diagram_counts` | component |
| 2 | `pill_panel` | component |
| 3 | `tagline` | component |
| 4 | `pulse_flow` | component |

## Rollout / migration
None — new code.
