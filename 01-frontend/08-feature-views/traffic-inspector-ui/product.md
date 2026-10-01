# Product Spec: Traffic Inspector View

**Section:** 01-frontend/08-feature-views · **Spec:** traffic-inspector-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0, ml-dataset-and-model@1.0.0, rule-format@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
DEEP TRAFFIC INSPECTION — ACTIVE SITE ACCESS: a live table of requests (domain, IP, method, size, status) with request detail (components, request and response headers).

## Problem
Prototype traffic screen.

## Goals
- Live table
- Request detail panel
- Filters
- Link to block/policy

## Non-goals
- Bodies (never stored)

## Behavior
1. Table columns DOMAIN, IP, METHOD, SIZE, STATUS update live; raw sockets show "(no http) raw socket" and unknown ports flagged.
2. Clicking a row shows REQUEST DETAIL: domain, ip · method · tls · bytes, COMPONENTS, REQUEST HEADERS, RESPONSE HEADERS (redacted values shown as RedactedValue).
3. Footer reads "every request is captured with bodies + secrets redacted before write · click a row to inspect its components and headers".
4. Row actions: Block domain / Create policy (prefilled) via ActionUI or privacy editor.
5. When traffic inspection is off, the view explains how to enable it per app.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `traffic.list_requests / get_request` | data |
| `events.subscribe (web)` | live |
| `response.block_domain` | via ActionUI |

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
- Components: `DataTable`, `KeyValueList`, `RedactedValue`
- States to design: off, live, empty, detail open
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
