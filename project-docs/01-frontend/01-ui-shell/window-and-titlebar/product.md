# Product Spec: Window and Custom Title Bar

**Section:** 01-frontend/01-ui-shell · **Spec:** window-and-titlebar
**Contracts:** app-feature-interface@1.0.0, config-schema@1.0.0
**Decisions:** —

## Summary
A frameless Tauri window with Symbiot's own title bar: wordmark, project switcher slot, tabs slot, status slot and window buttons — draggable and resizable like a native window.

## Problem
The system title bar breaks the Warp-style look and can't hold Symbiot's controls.

## Goals
- `decorations: false` window
- Drag region
- Custom min/max/close
- Resize edges on Linux
- Double-click to maximize

## Non-goals
- macOS/Windows window chrome
- Multiple windows (v1 single window)

## Behavior
1. The window starts frameless at the last saved size/position (default 1280×800, min 960×600).
2. The title bar is 38 px high; empty areas are drag regions (`data-tauri-drag-region`); double-click toggles maximize.
3. Minimize, maximize/restore and close buttons call the Tauri window API and have accessible labels.
4. A 6 px invisible resize border on all edges and corners starts native resizing via `startResizeDragging` (Linux has no system edges when frameless).
5. Closing the window hides the App to the system tray if `ui.close_to_tray` is true, else quits; the Agent is unaffected either way.
6. The title bar shows the SYMBIOT wordmark, then slots filled by project switcher, tabs and status (from other specs).

## Plain-language layer
- Tray tooltip: "Symbiot — protecting this machine"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `SettingsStore` | window geometry, close_to_tray |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ui.close_to_tray` | bool | `true` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `TitleBar`, `IconButton`
- States to design: focused, unfocused (dimmed title), maximized
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
