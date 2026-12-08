# Product Spec: Agent Health Strip

**Section:** 01-frontend/01-ui-shell · **Spec:** agent-health-strip
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, alert-schema@1.0.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
A thin strip under the title bar that answers "is Symbiot itself OK?" — separate from threat alerts: integrity (tampering), probes, modules, capture, storage and unexpected stops.

## Problem
A security agent is the first thing an attacker tries to blind. Self-protection raises alerts, but they sit among threat alerts; the user needs a constant, separate signal that Symbiot itself is intact.

## Goals
- Three clear states
- Tamper always visible and not dismissible
- One click to a full Agent Health panel
- Multi-Agent summary

## Non-goals
- Replacing the alert inbox
- Fixing problems from the strip (actions go through their own views)

## Behavior
1. The strip shows "Agent healthy" (`--ok`), "Agent needs attention — <reason>" (`--warn`) or "Agent integrity at risk — <reason>" (`--hot`), computed from `system.status` and open alerts tagged `self_tamper`.
2. An open `self_tamper` alert (rule SYM-SELF-0001) always sets the integrity state, cannot be dismissed from the strip, and links to its alert card.
3. Module health Degraded or Failed, drops in the last 5 minutes, capture paused, storage writes paused (disk nearly full) or `over_budget` set the attention state with the specific reason.
4. An `agent/start` event tagged `unclean_stop` in the last 24 h shows "Symbiot was stopped unexpectedly at <time>" until the user acknowledges it.
5. Clicking the strip opens the Agent Health panel: service state and uptime, version, kernel, modules with health, events/s and drops, CPU and memory against budget, storage use from `storage.stats`, and the time of the last self-check.
6. With several Agents in the active project, the strip shows the worst state and names the machine ("raspberry pi: Agent needs attention — …").
7. The strip uses its own compact style under the title bar and never looks like an alert card.

## Plain-language layer
- "Agent healthy"
- "Agent needs attention — the Docker watcher can't reach Docker"
- "Agent integrity at risk — something changed Symbiot's config"
- "Symbiot was stopped unexpectedly at 03:12"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.status` | health, modules, capture, budget |
| `alerts.query` | open `self_tamper` alerts |
| `events.query` | `agent/start` tagged `unclean_stop` |
| `storage.stats` | storage use in the panel |

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | active project and Agents |
| `Navigator` | open alert card |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show Agent health` | opens the panel |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `AgentHealthStrip`, `Panel`, `KeyValueList`
- States to design: healthy, attention, integrity at risk, unclean stop, offline, several Agents
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
