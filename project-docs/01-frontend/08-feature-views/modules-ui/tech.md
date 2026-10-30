# Tech Spec: Modules View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Panels as sub-components keyed by module id; unknown modules get a generic panel from their tools.

## Target layout
- `app/src/features/views/modules/` — List.tsx, panels/<module>.tsx, GenericPanel.tsx

## Proposed changes
### 1. List
—

### 2. Panels
—

### 3. Generic panel
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `module_list` | component |
| 2 | `assessment_panels` | component |
| 3 | `usb_panel` | component |
| 4 | `killswitch_panel` | component |
| 5 | `health_panel` | component |
| 6 | `run_now` | component |
| 7 | `module_detail_links` | component |

## Rollout / migration
None — new code.
