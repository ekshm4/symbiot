# Product Spec: Component Palette

**Section:** 01-frontend/07-canvas-builder · **Spec:** component-palette
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
"ADD COMPONENT →" palette with DOCKER, POSTGRES, VPN, USB CAM and CRON that places a new node and asks Copilot to draft how to wire it into capture.

## Problem
Adding monitoring for a service should be as easy as dragging it in.

## Goals
- Palette items with sub-labels
- Drop to add
- Triggers drafted command

## Non-goals
- User-defined component types in v1

## Behavior
1. Palette items: DOCKER, POSTGRES (db · port 5432), VPN, USB CAM (/dev/video2), CRON, each draggable or clickable.
2. Dropping an item creates a node at the drop point with state "not wired" and opens its drafted-command card.
3. An item already present shows as disabled with "already on canvas".
4. Without AI, the card shows the built-in template command for that component instead of a Copilot draft.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `CanvasNode`, `Button`
- States to design: available, already added
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
