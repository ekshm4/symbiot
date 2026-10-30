# Tech Spec: Window and Custom Title Bar

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Tauri v2 window config + a React TitleBar; capabilities allow `core:window:*` needed actions only.

## Target layout
- `app/src-tauri/tauri.conf.json` — window: decorations false, transparent false
- `app/src-tauri/capabilities/window.json` — allow minimize, toggle-maximize, close, start-dragging, start-resize-dragging, set-size, set-position
- `app/src-tauri/src/window/geometry.rs` — save/restore geometry
- `app/src/shell/TitleBar.tsx` — layout + slots
- `app/src/shell/ResizeEdges.tsx` — edge handles

## Proposed changes
### 1. Window config + capabilities
—

### 2. TitleBar
—

### 3. Resize edges
—

### 4. Tray
`tauri-plugin-tray`/v2 tray API.

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `window_restores_geometry` | component |
| 2 | `titlebar_drag_and_dblclick` | e2e |
| 3 | `window_buttons` | component |
| 4 | `resize_edges` | e2e |
| 5 | `close_behavior` | component |
| 6 | `titlebar_slots` | component |

## Rollout / migration
None — new code.
