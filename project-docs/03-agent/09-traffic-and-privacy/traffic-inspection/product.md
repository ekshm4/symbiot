# Product Spec: Traffic Inspection

**Section:** 03-agent/09-traffic-and-privacy · **Spec:** traffic-inspection
**Contracts:** module-interface@1.1.0, proxy-policy-format@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
Record every request from watched apps — domain, IP, method, size, status, TLS version and redacted headers — and provide the request detail the Traffic view shows.

## Problem
The prototype's 'deep traffic inspection' table and request detail need a data source.

## Goals
- `web/access` events
- Request detail tool (components, request/response headers)
- Bodies never stored

## Non-goals
- Storing request/response bodies
- Content search

## Behavior
1. Each intercepted or plain HTTP request emits `web/access` with url.domain, url.path (query string redacted of secret-looking params), method, status, request/response bytes, TLS version, redacted headers, process.
2. Passthrough TLS connections emit one `web/access` per connection with SNI domain and bytes, and `http.request.method` absent.
3. `traffic.get_request {event_id}` returns components (scheme, host, path, query keys), request headers and response headers, all redacted (Cookie values show `••• redacted •••`).
4. Request and response bodies are never stored; only their sizes.
5. Raw sockets without HTTP (e.g. `CONNECT unknown :4242`) appear as `(no http) raw socket` entries from network capture (not duplicated here).

## Plain-language layer
- Footer: "every request is captured with bodies + secrets redacted before write · click a row to inspect its components and headers"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `traffic.list_requests` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `traffic.get_request` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `web/access` | requests |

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
