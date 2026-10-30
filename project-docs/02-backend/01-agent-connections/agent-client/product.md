# Product Spec: Agent Client

**Section:** 02-backend/01-agent-connections · **Spec:** agent-client
**Contracts:** app-feature-interface@1.0.0, app-agent-protocol@1.0.0, tool-api@1.1.0, auth-and-pairing@1.0.0
**Decisions:** —

## Summary
The Rust-side JSON-RPC client for each Agent connection and the TypeScript `AgentClient` facade the whole App uses.

## Problem
Every view needs one reliable, typed way to call tools, query, subscribe and plan against any Agent.

## Goals
- Local socket + mTLS transports
- Handshake
- Calls, queries, subscriptions
- Batching to the webview
- Typed TS facade

## Non-goals
- Pairing UX (next spec)
- Offline caching of Agent data

## Behavior
1. On connect the client sends `system.hello` and refuses Agents with an unknown protocol major version, showing "This machine runs a newer/older Symbiot (<version>). Update to connect."
2. `call`, `queryEvents`, `queryAlerts`, `plan`, `cancel`, `tools` map 1:1 to Tool API methods with typed results and errors (error `code` preserved).
3. `confirm` always sends actor `human`; the method is only exported to 01-frontend/04 (lint-enforced).
4. Subscriptions are forwarded to the webview in batches of ≤ 200 items or every 100 ms, with `dropped` counts passed through.
5. Requests time out after the tool's `timeout_ms` + 5 s (default 35 s) with `TIMEOUT`.
6. After reconnect, subscriptions are re-established and missed events fetched by `after_sequence`.
7. Webview JavaScript never receives TLS keys or certificates.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.hello` | handshake |
| `tools.call / events.query / alerts.query / actions.*` | facade |
| `events|alerts|actions.subscribe` | live data |

## Services used
| Service | Use |
|---|---|
| `AgentClient` | implements |

## Provides to other sections
- `AgentClient`

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: none
- States to design: connecting, connected, version mismatch, offline
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
