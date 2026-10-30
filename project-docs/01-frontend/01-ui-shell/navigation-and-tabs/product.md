# Product Spec: Navigation and Tabs

**Section:** 01-frontend/01-ui-shell · **Spec:** navigation-and-tabs
**Contracts:** app-feature-interface@1.0.0, config-schema@1.0.0
**Decisions:** —

## Summary
Top-level tabs for the views registered by feature modules (PIPELINE, GLOBE, TRAFFIC, SERVICES, PRIVACY, CORE, RIVER, CANVAS…), canvas sub-modes (DATA, TRAINING, RULES), and a 'jump to section' menu.

## Problem
Many independent features must appear as one coherent app without the shell knowing them in advance.

## Goals
- Registry-driven views
- Tabs in title bar
- Canvas sub-mode switcher
- Keyboard switching
- Deep links

## Non-goals
- User-rearrangeable layouts (later)

## Behavior
1. Views registered with `area: "main"` appear as tabs sorted by `order`; views with `requires` not met are hidden (e.g. `ai` when no model).
2. `Ctrl+1…9` switch to the Nth tab; `Ctrl+Tab`/`Ctrl+Shift+Tab` cycle.
3. Views with `area: "canvas-mode"` appear as the canvas mode switcher (prototype: CANVAS · DATA · TRAINING · RULES).
4. The JUMP TO SECTION menu lists all views and palette-searchable sections.
5. `Navigator.go(viewId, params)` navigates and records history; `Alt+←/→` goes back/forward.
6. An unknown view id shows an empty state with a link back, never a crash.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `Navigator` | implements |

## Provides to other sections
- `Navigator` service

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Tabs`, `EmptyState`
- States to design: active tab, hidden (requirement unmet), empty
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
