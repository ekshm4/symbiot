# Tech Spec: Agent Health Strip

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Mounted by the shell directly below the title bar; reads status pushes already delivered to the status bar.

## Target layout
- `app/src/shell/health-strip/HealthStrip.tsx` — strip component
- `app/src/shell/health-strip/HealthPanel.tsx` — detail panel
- `app/src/shell/health-strip/state.ts` — `deriveHealth(status, alerts, events) -> HealthState`

## Proposed changes
### 1. State derivation
Pure function over status, alerts and events.

### 2. Strip and panel
Components and navigation.

### 3. Multi-Agent summary
Worst-state reduction across the project.

## Data and contracts
Uses generated contract types; adds App-local `HealthState`.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `three_states` | unit |
| 2 | `tamper_not_dismissible` | component |
| 3 | `attention_reasons` | unit |
| 4 | `unclean_stop_ack` | component |
| 5 | `health_panel_fields` | component |
| 6 | `multi_agent_worst` | unit |
| 7 | `distinct_style` | visual |

## Rollout / migration
None — new code, no existing data or users.
