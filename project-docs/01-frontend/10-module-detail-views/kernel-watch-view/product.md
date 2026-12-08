# Product Spec: Kernel Watch

**Section:** 01-frontend/10-module-detail-views · **Spec:** kernel-watch-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Sensitive system activity in plain words: root commands, privilege gains, kernel modules, one program reading another's memory, fileless execution, foreign eBPF and sniffing.

## Problem
Kernel Watch exposes `list_recent` and `get_watch_set`, but people only saw its alerts.

## Goals
- Grouped recent activity
- Plain sentence per item
- What is watched
- Expected elevations dimmed

## Non-goals
- Changing the watch set (fixed by the module)

## Behavior
1. `kernel_watch.list_recent` items are grouped by tag (root commands, privilege gains, kernel modules, cross-process access, fileless execution, foreign eBPF, sniffing, abnormal exits) with counts and severity.
2. Each item shows the module's plain sentence, program, parent, user and time; the technical toggle shows the syscall and raw fields.
3. "What's watched" (`kernel_watch.get_watch_set`) lists monitored activity in plain words.
4. Elevations through sudo, su, pkexec or doas are dimmed and labeled "expected".
5. Filters by tag and program.

## Plain-language layer
- "A program got admin powers without using sudo. That's unusual and can be an attack."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `kernel_watch.list_recent` | list |
| `kernel_watch.get_watch_set` | what's watched |

## Services used
| Service | Use |
|---|---|
| `AiService` | Explain |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show kernel activity` | nav |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `EventRow`, `Panel`, `RiskBadge`
- States to design: quiet, activity, filtered
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
