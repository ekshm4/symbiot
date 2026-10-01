# Product Spec: Scheduled Tasks

**Section:** 01-frontend/10-module-detail-views · **Spec:** cron-history-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Every cron entry and systemd timer in plain words, what changed and when each ran — so persistence tricks are easy to spot.

## Problem
Cron Watch exposes entries and run history, but no screen used them.

## Goals
- Entries in plain words
- Change diffs
- Run history
- Suspicious entries linked to alerts

## Non-goals
- Editing crontabs

## Behavior
1. `cron_watch.list_entries` shows user, schedule in plain words ("every day at 03:00"), command (redacted), source file and first seen.
2. Changes (`configuration/change`) show line-level diffs.
3. Each entry's run history (`cron_watch.get_history`) shows time, exit code, duration and program.
4. Entries flagged by built-in rules (running from /tmp, hidden paths, `curl | sh`) link to their ACT NOW alert.
5. Filters by user and by cron versus systemd timers.

## Plain-language layer
- "A new scheduled task runs a hidden program from /tmp every 5 minutes. This is a common way malware restarts itself."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `cron_watch.list_entries` | entries |
| `cron_watch.get_history` | runs |

## Services used
| Service | Use |
|---|---|
| `Navigator` | alert links |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show scheduled tasks` | nav |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `DiffView`, `RiskBadge`
- States to design: none, entries, entry selected
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
