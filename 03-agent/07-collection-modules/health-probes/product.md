# Product Spec: Health Probes

**Section:** 03-agent/07-collection-modules · **Spec:** health-probes
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Measure disk space, inode use, memory, swap, load and temperatures on a schedule, and warn before the machine runs out of something.

## Problem
Full disks and runaway load break everything, including security logging; the prototype's cleanup plan verifies free space.

## Goals
- Metric events every 60 s
- Thresholds with alerts
- Tools for plans (verify free space)

## Non-goals
- Process list polling (live via capture)
- USB polling (live via udev)
- Arbitrary user commands (removed for safety)

## Behavior
1. Every 60 s the module emits `host/info` metrics: disk used % and free bytes per mounted filesystem (excluding tmpfs/overlay), inode used %, memory and swap used %, load 1/5/15, and CPU/SoC temperature when available.
2. Built-in rules: disk ≥ 90% → WATCH, ≥ 97% → ACT NOW (suggest the docker cleanup template when Docker images use > 5 GB); memory ≥ 95% for 5 min → WATCH; temperature ≥ 85 °C → WATCH.
3. `health_probes.disk_usage {path?}` returns current usage immediately (used as plan verification step).
4. Values are emitted as `event.kind: metric` and never exceed 1 event per metric per interval.

## Plain-language layer
- "Your main disk is 93% full. Symbiot can suggest safe things to clean up. [Free up space]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `health_probes.disk_usage` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `health_probes.snapshot` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `host/info` | metrics |

## Config
Under `[modules.health_probes]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `interval_sec` | int | `60` | 10–3600 |
| `disk_warn_pct` | int | `90` | 50–99 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
