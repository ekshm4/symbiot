# Tech Spec: Status Bar

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Subscribes to `AgentClient.onStatus` for all agents.

## Target layout
- `app/src/shell/StatusBar.tsx` — bar
- `app/src/shell/KillSwitchBanner.tsx` — banner
- `app/src/theme/ThemeService.ts` — theme service (CSS variables from tokens)
- `app/src/shell/Notifier.tsx` — toasts

## Proposed changes
### 1. Status bar
—

### 2. Banners
—

### 3. Theme service
Tokens → CSS vars; OS reduce-motion.

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `capture_pill` | component |
| 2 | `latency_text` | component |
| 3 | `local_badge_truthful` | component |
| 4 | `killswitch_banner` | component |
| 5 | `paused_banner` | component |
| 6 | `theme_and_mode_toggles` | component |
| 7 | `offline_state` | component |
| 8 | `outbound_badges` | component |

## Rollout / migration
None — new code.
