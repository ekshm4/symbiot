# Product Spec: Performance Budget and Load Shedding

**Section:** 03-agent/02-capture-core · **Spec:** performance-budget
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Define, measure and enforce the capture layer's CPU, memory and latency limits, and shed load safely under floods.

## Problem
Symbiot must stay light (P8); a noisy machine or an attack flood must never make capture slow down the system.

## Goals
- Benchmarks in CI
- Per-source rate limits in the kernel
- Priority shedding
- Budget alarms

## Non-goals
- Pipeline queue shedding (03-agent/03 event-queue)

## Behavior
1. Each capture source has a per-CPU token bucket in BPF; events over the limit are counted and dropped in the kernel.
2. Default per-source limits: process 5,000/s, network 5,000/s, dns 2,000/s, syscall 2,000/s, file 3,000/s.
3. Shedding order under pressure is file → syscall → dns → network → process (process events are shed last).
4. The `flood` fixture workload (50k events/s for 10 s) keeps symbiotd CPU < 25% of one core and returns to baseline within 5 s after.
5. A CI benchmark job records CPU, RSS and latency percentiles per source and fails the build if the section budget is exceeded by > 10%.
6. Drop counts per source appear in `system.status` metrics.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `agent/error` | sustained shedding > 30 s (tag `capture_shedding`) |

## Config
Under `[capture.limits]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.limits.<source>_eps` | int | `see behavior 2` | 100–100000 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
