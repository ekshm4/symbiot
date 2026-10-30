# Product Spec: Audit Log

**Section:** 03-agent/04-action-executor · **Spec:** audit-log
**Contracts:** agent-internal-interfaces@1.0.0, storage-api@1.0.0
**Decisions:** —

## Summary
An append-only, hash-chained record of every tool call, plan change, confirmation, config change, pairing event and AI activity.

## Problem
Trust requires proof: what ran, who asked, who confirmed, under which profile — and evidence if someone edits history.

## Goals
- Implements `AuditLog`
- Hash chain
- Query API
- No delete/edit API
- Retention floor 90 days

## Non-goals
- Remote/off-box log shipping
- Signing with hardware keys

## Behavior
1. Every `ToolRouter::invoke` call, plan state change, confirmation, config change, pairing/revocation and `ai.record` writes exactly one audit record.
2. Each record stores `hash = SHA-256(prev_hash || canonical_json(record_without_hash))`.
3. `audit.verify` recomputes the chain and reports the first broken record id, or `ok`.
4. No tool or method can update or delete audit records; retention deletion removes whole oldest segments and records a `segment_pruned` record carrying the last pruned hash.
5. `audit.query` filters by time, actor type, kind and subject, newest first, max 1,000 per page.
6. Inputs and details are redacted before write.

## Plain-language layer
- Audit row: "<time> · <who> · <what> · <result>" e.g. "20:14 · You · Blocked 91.207.4.18 · done"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `audit.query` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `audit.verify` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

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
