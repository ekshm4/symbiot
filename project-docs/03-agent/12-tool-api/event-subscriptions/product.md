# Product Spec: Event Subscriptions

**Section:** 03-agent/12-tool-api · **Spec:** event-subscriptions
**Contracts:** tool-api@1.1.0, app-agent-protocol@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Stream live events, alerts, plan updates and status to clients with filters, batching and back-pressure that never slows capture.

## Problem
The App's live views (event stream, globe, traffic, plan panel) need push updates, and a slow client must never hurt the Agent.

## Goals
- `events|alerts|actions.subscribe`
- Batching (200 items / 100 ms)
- Drop-oldest per subscription
- Resume after reconnect

## Non-goals
- Durable queues per client

## Behavior
1. `events.subscribe {where}` compiles the condition once and pushes matching events as `events.push` notifications batched up to 200 items or 100 ms.
2. Each subscription buffers at most 5,000 items; overflow drops oldest and the next push includes `dropped: n`.
3. A client may hold at most 16 subscriptions.
4. `system.push` is sent on status changes (pause, kill switch, module health) within 1 s.
5. After reconnect, `events.query {after_sequence}` returns missed stored events in order.
6. Unsubscribe or disconnect frees all subscription resources within 1 s.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
