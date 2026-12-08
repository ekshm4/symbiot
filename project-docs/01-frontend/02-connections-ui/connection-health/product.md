# Product Spec: Connection Health

**Section:** 01-frontend/02-connections-ui · **Spec:** connection-health
**Contracts:** app-feature-interface@1.0.0, app-agent-protocol@1.0.0, tool-api@1.1.0, auth-and-pairing@1.0.0
**Decisions:** —

## Summary
Watch every connection, reconnect with backoff, show clear offline states, and measure round-trip latency.

## Problem
Remote machines drop; users must see it immediately and nothing should silently show stale data.

## Goals
- Keepalive
- Backoff 1→30 s
- Stale-data marking
- Latency measurement

## Non-goals
- Alerting via external channels

## Behavior
1. The client sends `system.ping` every 15 s and marks the connection offline after 3 misses.
2. Reconnect uses exponential backoff 1, 2, 4, 8, 16, 30 s (cap) with jitter ±20%.
3. While offline, views showing that Agent's data display the disconnected overlay and the last-updated time.
4. Round-trip latency p50 over the last minute is exposed per Agent.
5. A toast announces offline/online transitions for remote Agents once per transition.

## Plain-language layer
- "Lost connection to raspberry pi. Reconnecting… (last update 20:14)"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.ping` | keepalive |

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
- Components: `StatusPill`, `Toast`
- States to design: online, reconnecting, offline
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
