# Product Spec: Alert Cards and Inbox

**Section:** 01-frontend/03-user-layer · **Spec:** alert-cards
**Contracts:** app-feature-interface@1.0.0, alert-schema@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
An inbox of alerts where each card leads with one plain sentence, a risk label and one primary action, with Explain and Not a problem always available.

## Problem
Raw alerts overwhelm non-coders; they need one clear sentence and one safe button.

## Goals
- Inbox sorted by risk then time
- Card: what / why / todo
- Primary suggested action via ActionUI
- Explain (AI) and Not a problem
- Grouped repeats

## Non-goals
- Editing rules from a card (rules-ui)

## Behavior
1. The inbox lists open alerts sorted by severity desc then `alert.updated` desc, across the active machine (or project in aggregated mode, tagged by machine).
2. Each card shows RiskBadge, `summary.what` (large), `summary.why`, `summary.todo`, machine name, relative time and `×<group.count>` when > 1.
3. The first `suggested_action` renders as the primary button labeled with its `label`; clicking calls `ActionUI.proposeTool` — nothing executes from the card itself.
4. Explain streams `AiService.explain({alert})` into the card; when AI is unavailable, Explain shows the no-model empty state link instead.
5. Not a problem sets status `false_positive` (asks for an optional note) and removes the card with an Undo toast for 10 s.
6. New ACT NOW alerts raise a desktop notification (if permitted) with `summary.what` only.
7. Empty inbox shows: "All clear. Symbiot is watching — nothing needs you right now."

## Plain-language layer
- Buttons: "Block it", "Explain", "Not a problem"
- Empty: "All clear. Symbiot is watching — nothing needs you right now."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `alerts.query / alerts.subscribe` | inbox |
| `alerts.set_status` | acknowledge / false positive / resolve |

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | alerts |
| `ActionUI` | suggested actions |
| `AiService` | explain |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Open alerts` | nav |
| `Mark alert as not a problem` | alerts.set_status |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `AlertCard`, `RiskBadge`, `Button`, `Toast`, `EmptyState`
- States to design: empty, loading, live new alert, grouped, AI unavailable, offline agent
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
