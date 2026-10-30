# Product Spec: Core

**Section:** 01-frontend/09-visual-views · **Spec:** core
**Contracts:** app-feature-interface@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
The SYMBIOT — LOCAL OBSERVABILITY CORE overview: the local core in the middle (SQLITE · ON-DEVICE · YOURS) with its inputs (network, camera, mic, commands, agent runs, self-audit) and outputs (redaction, sqlite, features, isolation forest, anomalies) as clickable pills.

## Problem
Prototype Core view explains how Symbiot works, visually, to non-coders.

## Goals
- Core diagram with live counts
- Clickable pills with explanations
- Tagline

## Non-goals
- Editing configuration from the diagram

## Behavior
1. The diagram shows the core with pills NETWORK, CAMERA, MIC, COMMANDS, AGENT RUNS, SELF-AUDIT → REDACTION → SQLITE → FEATURES → ISOLATION FOREST → ANOMALIES, each with a live count (events/min or totals).
2. "NODE — CLICK ANY PILL" panel shows a plain explanation and key-value facts for the selected pill.
3. Tagline "See everything. Share nothing." and "SQLITE · ON-DEVICE · YOURS" are shown.
4. Pulse animations reflect live flow and stop with reduced motion.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.status` | counts |
| `ml.list_models` | model state |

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
- Components: `Panel`, `KeyValueList`
- States to design: live, paused, no model
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
