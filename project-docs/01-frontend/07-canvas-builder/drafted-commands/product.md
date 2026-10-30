# Product Spec: Drafted Commands

**Section:** 01-frontend/07-canvas-builder · **Spec:** drafted-commands
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.0.0
**Decisions:** —

## Summary
Cards where the Copilot (or template) proposes the exact `symbiot` command to wire a component, with its reason — and APPLY runs it only through a confirmed plan.

## Problem
Prototype: "DRAG · COPILOT DRAFTED CMD" — "the copilot reads what you dropped in and drafts the exact command … nothing runs until you approve."

## Goals
- Card with command, reason, button
- Copilot draft or template
- APPLY → plan via ActionUI
- States RAN / COMMITTED

## Non-goals
- Running arbitrary shell commands (commands map to Agent tools)

## Behavior
1. Each card shows label, time, `$ <command>`, reason text and a button (APPLY).
2. Commands are parsed into Agent tool calls (e.g. `symbiot watch docker …` → `config.set modules.container_watch`); unparseable drafts are shown with "can't apply this draft" and never run.
3. APPLY calls `ActionUI.proposeTool`; the card shows ✓ RAN after the plan completes.
4. The panel footer reads "THE LLM DRAFTS — YOU APPROVE & RUN. NOTHING EXECUTES AUTOMATICALLY."

## Plain-language layer
- "container spawns + exec + outbound are the highest-signal events — wires the docker socket into capture, read-only."
- "THE LLM DRAFTS — YOU APPROVE & RUN. NOTHING EXECUTES AUTOMATICALLY."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `config.set / system.set_module_enabled` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `AiService` | draft('command') |
| `ActionUI` | apply |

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
- Components: `Panel`, `Button`
- States to design: drafting, ready, applied, can't apply
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
