# Product Spec: Event Queue

**Section:** 03-agent/03-event-pipeline · **Spec:** event-queue
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
Accept events from every producer without ever blocking them, rate-limit with a leaky bucket, shed by priority, and account for every drop.

## Problem
Capture and modules produce bursts; if the pipeline blocks, capture stalls or memory explodes. Symbiot needs Wazuh-style anti-flooding even with no network hop.

## Goals
- Implements `EventSink`
- Bounded memory
- Leaky-bucket rate limiting
- Priority shedding
- Drop accounting

## Non-goals
- Kernel-side rate limiting (03-agent/02)
- Persistence of queued events across crashes

## Behavior
1. `EventSink::emit` returns in < 5 µs p99 and never awaits.
2. The queue holds at most `capture.queue_capacity` events (default 50,000).
3. Sustained intake above `capture.rate_limit_eps` with bursts up to `capture.burst` is admitted; beyond that, events are shed.
4. Priority classes: P0 `process/*`, `network/connection`, `syscall/admin`, `action/*`, `agent/*`; P1 other security categories; P2 `metric`, `log`, `file/access` coalesced. Shedding drops P2 first, then P1; P0 is shed only when the queue is 100% full.
5. Every 10 s with drops, one `agent/error` event tagged `queue_shedding` reports counts per category (itself P0).
6. While capture is paused (health-and-metrics), emits are discarded without counting as drops.

## Plain-language layer
- Status detail: "Symbiot is very busy and skipped <n> low-priority events in the last minute. Important events are still recorded."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `agent/error` | shedding report |

## Config
Under `[capture]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.queue_capacity` | int | `50000` | 1000–1000000 |
| `capture.rate_limit_eps` | int | `5000` | 100–200000 |
| `capture.burst` | int | `20000` | ≥ rate |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
