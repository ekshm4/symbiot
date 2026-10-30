# Product Spec: Health and Metrics

**Section:** 03-agent/01-runtime · **Spec:** health-and-metrics
**Contracts:** agent-internal-interfaces@1.0.0, tool-api@1.0.0
**Decisions:** —

## Summary
Report the Agent's own health and performance: capture state, module health, event rates, drops, latency, CPU and memory.

## Problem
The status bar (CAPTURING/PAUSED, latency) and users need proof Symbiot is working and staying light.

## Goals
- Implements `StatusService`
- `system.status` data
- Internal metrics
- Capture pause/resume state

## Non-goals
- Prometheus/remote metrics export
- Host health probes (that's 03-agent/07 health-probes)

## Behavior
1. `system.status` returns: capture state (`capturing|paused`), per-capability latency p50 (net, proc, file, dns), events/s, drops last 5 min, queue depth, CPU %, RSS MB, module health list, kill switch state, uptime, versions.
2. `capture.pause` stops event emission from capture and modules (probes stay attached) and sets state `paused`; `capture.resume` restores it.
3. While paused, live subscribers receive a `system.push` with `paused: true` within 1 s.
4. CPU and RSS are sampled every 5 s from `/proc/self`.
5. If Agent CPU exceeds 10% of one core for 60 s, an `agent/error` event with `symbiot.tags: ["over_budget"]` is emitted.

## Plain-language layer
- Status bar: "CAPTURING · net 0.4 ms · proc 0.2 ms" / "PAUSED — nothing is being recorded"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `system.status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `capture.pause` | write | yes | human, remote_human |
| `capture.resume` | write | yes | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `agent/change` | pause/resume |
| `agent/error` | over budget |

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
`capture.pause` is forbidden to AI actors (operator-permissions §2).

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
