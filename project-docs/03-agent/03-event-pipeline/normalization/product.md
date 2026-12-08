# Product Spec: Normalization

**Section:** 03-agent/03-event-pipeline · **Spec:** normalization
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.0.0, storage-api@1.0.0
**Decisions:** —

## Summary
Validate every event against `event-schema` v1, fill the envelope (id, sequence, ingested time, agent, host), apply a final redaction pass, and store it.

## Problem
Producers are built by different agents; one malformed event must not corrupt storage or confuse rules and views.

## Goals
- Schema validation
- Envelope fill
- Final redaction safety net
- Write to events store
- Publish to subscribers

## Non-goals
- Parsing raw logs into fields (Log Stream decoders, 03-agent/07)
- Enrichment (next spec)

## Behavior
1. Events missing required producer fields (`@timestamp`, `event.kind`, `event.category`, `event.type`, `event.action`, `event.module`) are rejected, counted per module, and logged once per minute per module.
2. The normalizer assigns `event.id` (ULID), `event.sequence` (monotonic, persisted across restarts), `event.ingested`, `agent.*`, `host.hostname` and `schema.version`.
3. An unknown `event.category`/`event.type` pair is rejected (not coerced).
4. The Redactor runs on every event again before storage; any new redaction is recorded and counted as `late_redaction` for the producing module.
5. Events larger than 64 KB are truncated field-by-field (longest text first) and tagged `truncated`.
6. Stored events are written in batches (≤ 500 or 50 ms) and are queryable via `EventStore::query` within 200 ms of emit.
7. Every stored event is published to matching live subscriptions after enrichment.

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
