# Tech Spec: Component Palette

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Templates bundled as data.

## Target layout
- `app/src/features/canvas/palette/` — Palette.tsx, templates.ts

## Proposed changes
### 1. Palette
—

### 2. Templates
docker: `symbiot watch docker --socket /var/run/docker.sock --events create,exec,net`; usb cam: `symbiot capture device /dev/video2 --on-open --frame-delay 3`; cron: `symbiot watch cron --user $(whoami) --diff-crontab --on-run`

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `palette_items` | component |
| 2 | `drop_creates_node` | component |
| 3 | `no_duplicates` | component |
| 4 | `template_without_ai` | component |

## Rollout / migration
None — new code.
