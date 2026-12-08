# Product Spec: Details View (technical truth)

**Section:** 01-frontend/03-user-layer · **Spec:** details-view
**Contracts:** app-feature-interface@1.0.0, alert-schema@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
One click from any alert or event shows the full technical evidence: raw fields, rule id and version, MITRE techniques with names, process lineage, detector score, and the evidence events.

## Problem
Engineers must be able to verify everything; hiding details would break trust (P7).

## Goals
- Field tree of primary event
- Evidence list
- Rule and detector info
- MITRE names
- Copy as JSON

## Non-goals
- Editing data

## Behavior
1. Details open in a side panel showing `technical.title`, detector (rule id/version or model version with score and threshold), MITRE ids with names (via `mitre.lookup`).
2. The primary event is shown as a collapsible field tree; redacted fields show `RedactedValue` with the reason.
3. Evidence events are listed newest first with links to open each.
4. Process lineage renders as a chain (e.g. systemd → cron → .sysupd) with pids in Pro.
5. "Copy JSON" copies the alert and primary event (already redacted).
6. In Pro view the details panel opens expanded by default.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `alerts.get / events.query` | evidence |
| `mitre.lookup` | technique names |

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
- Components: `KeyValueList`, `RedactedValue`, `Panel`
- States to design: loading, evidence missing (retention), offline
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
