# Product Spec: Node Graph

**Section:** 01-frontend/07-canvas-builder · **Spec:** node-graph
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Render the machine as nodes and animated edges from live Agent data, with pan, zoom and selection.

## Problem
Users understand systems visually; the canvas shows how data flows between parts of their machine.

## Goals
- React Flow graph
- Nodes from inventory + canvas layout
- Edge activity animation
- Pan/zoom/select
- Layout persisted

## Non-goals
- Arbitrary diagramming

## Behavior
1. The default graph has nodes SYSTEM (cam · mic · kernel), MY APP, CHROME (permissions · tabs), VIDEO CALL, SHELL (commands · agent), AUDIO OUT (routing · monitor), each with a sub-label and badge.
2. Edges animate (`--anim-flow`) while matching events flow between the nodes' entities in the last 5 s.
3. Scroll zooms (10%–400%), dragging empty space pans, `+`/`−` buttons and zoom text work; `⌫` deletes the selected user-added node (not default nodes).
4. Node positions and user-added nodes persist per Agent in app storage.
5. The hint line reads "scroll to zoom · drag empty space to pan · drag a node's ◦ onto another to connect".
6. The graph shows "this machine · 6 nodes" style summary used by the project switcher.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `events.subscribe` | edge activity |
| `system_map.get_inventory` | node details |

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
- Components: `CanvasNode`, `CanvasEdge`, `IconButton`
- States to design: empty agent, live, offline, reduced motion (static edges)
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
