# Product Spec: River

**Section:** 01-frontend/09-visual-views · **Spec:** river
**Contracts:** app-feature-interface@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
A flowing timeline where each category of activity (network, camera, mic, commands, agent runs, self-audit) is a lane, and events drift past — alerts glow.

## Problem
A calm, glanceable view of 'what is my machine doing right now'.

## Goals
- Lanes per category
- Time window 1–60 min
- Alert highlights
- Click to details

## Non-goals
- Analytics charts

## Behavior
1. Lanes: NETWORK, CAMERA, MIC, COMMANDS, AGENT RUNS, SELF-AUDIT, REDACTION, plus any category with events in the window.
2. Events render as marks positioned by time; alerts render with `--glow-hot`.
3. Window selector 1, 5, 15, 60 min.
4. Hover shows summary; click opens details.
5. Under flood, marks aggregate into density bands.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `events.subscribe / events.query` | data |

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
- Components: `Panel`
- States to design: quiet, busy, flood, reduced motion
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
