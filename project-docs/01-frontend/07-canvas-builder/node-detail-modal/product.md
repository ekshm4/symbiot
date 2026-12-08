# Product Spec: Node Detail Modal

**Section:** 01-frontend/07-canvas-builder · **Spec:** node-detail-modal
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Clicking a node or link opens details: path, capability, protocol, latency, notes and observer-drafted commands, with APPLY & CONNECT / CANCEL; media nodes open the video/audio editors.

## Problem
Prototype modal: PATH, capability label, PROTOCOL, LATENCY, OBSERVER-DRAFTED COMMANDS.

## Goals
- Detail fields from Agent data
- Drafted commands list
- Open media editors for VIDEO CALL / AUDIO OUT

## Non-goals
- Editing node internals beyond provided actions

## Behavior
1. The modal shows head, direction, PATH, capability (e.g. "TCP/UDP 5-tuple", "v4l2 / PipeWire", "ptrace + eBPF"), PROTOCOL and LATENCY from `system.status` metrics.
2. Drafted commands list with APPLY & CONNECT (via ActionUI) and CANCEL.
3. For VIDEO CALL → MY APP and AUDIO OUT → MY APP, "EDIT VIDEO" / "EDIT AUDIO" open the media editors from 01-frontend/08 via Navigator.
4. Esc closes; focus returns to the node.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.status` | latency |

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
- Components: `Modal`, `KeyValueList`, `Button`
- States to design: loading, ready, offline
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
