# Tech Spec: Media Controls (Video and Audio Editors)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Modals registered as views; opened by canvas.

## Target layout
- `app/src/features/views/media/` — VideoEditor.tsx, AudioEditor.tsx, AccessLog.tsx

## Proposed changes
### 1. Editors
—

### 2. Log
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `video_editor` | component |
| 2 | `audio_editor` | component |
| 3 | `apply_via_actionui` | component |
| 4 | `local_notice` | component |
| 5 | `access_log_view` | component |
| 6 | `disable_virtual_devices` | component |

## Rollout / migration
None — new code.
