# Product Spec: Event Stream and Pipeline View

**Section:** 01-frontend/03-user-layer · **Spec:** event-stream-view
**Contracts:** app-feature-interface@1.0.0, alert-schema@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
The live 'LOCAL PIPELINE — LIVE' view: a streaming, filterable list of events captured to storage (redacted first), with today's count and quick filters.

## Problem
The prototype's event stream shows Symbiot is alive and lets curious users watch what their machine does.

## Goals
- Live stream with pace control
- Filters by category/process/search
- Pause view
- Open details
- Today count

## Non-goals
- Labeling (ml-labeling-ui)
- Full log search engine

## Behavior
1. The stream shows new events with time, type, process and summary, visually adding at most one row per `ui.event_rate_sec` while the table view shows everything.
2. Header shows "EVENT STREAM — CAPTURED TO SQLITE (REDACTED FIRST)" and "<n> EVENTS TODAY".
3. Filter chips (NETWORK, CAMERA, MIC, COMMANDS, AGENT RUNS, SELF-AUDIT, …) and a search box translate into subscription conditions.
4. Pausing the view freezes rendering but keeps buffering (up to 10,000), with a "<n> new" button.
5. Dropped counts from the subscription show as "<n> events skipped for display".
6. Clicking a row opens the details panel.

## Plain-language layer
- "EVENT STREAM — CAPTURED TO SQLITE (REDACTED FIRST)"
- "1,284 EVENTS TODAY"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `events.subscribe / events.query` | stream |

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ui.event_rate_sec` | int | `3` | 1–10 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `EventRow`, `DataTable`, `Tabs`
- States to design: live, paused view, capture paused, empty, flood (skipped)
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
