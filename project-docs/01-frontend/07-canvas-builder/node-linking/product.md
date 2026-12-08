# Product Spec: Node Linking

**Section:** 01-frontend/07-canvas-builder · **Spec:** node-linking
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Drag from a node's port onto another node to link them, with live feedback whether the connection is possible, and a link banner when established.

## Problem
Prototype: "CONNECTING FROM … → drag onto another node to link", "CONNECTION POSSIBLE" / "CANNOT INTERCONNECT".

## Goals
- Port drag
- Compatibility rules
- Feedback states
- Link creation proposes wiring

## Non-goals
- Free-form edges between incompatible nodes

## Behavior
1. Dragging from a port shows "CONNECTING FROM <node> → drag onto another node to link".
2. Hovering a target shows "CONNECTION POSSIBLE" (teal) or "CANNOT INTERCONNECT" (amber) per a compatibility table (e.g. USB CAM → MY APP possible; CRON → AUDIO OUT not).
3. Dropping on a compatible node creates a pending link and a drafted command (e.g. MY APP → VIDEO CALL: `my app → video10`), applied only via APPLY & CONNECT.
4. Established links show "link established · <a> → <b>" briefly and become animated edges.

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
- Components: `CanvasEdge`
- States to design: dragging, possible, impossible, pending, established
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
