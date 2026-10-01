# Product Spec: Local Socket Server

**Section:** 03-agent/12-tool-api · **Spec:** local-socket-server
**Contracts:** tool-api@1.1.0, app-agent-protocol@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Serve the Tool API on `/run/symbiot/symbiotd.sock` to local users in the `symbiot` group, with JSON-RPC framing, handshake and method dispatch.

## Problem
The App, CLI and MCP bridge on the same machine need a fast, permission-checked way in.

## Goals
- Socket with correct ownership/mode
- SO_PEERCRED identity
- Handshake first
- Dispatch to services
- Errors per protocol

## Non-goals
- Remote connections (next spec)
- HTTP/REST

## Behavior
1. The socket is created `0660 root:symbiot`; a stale socket file is replaced at start.
2. A connecting process whose uid is not root and not in group `symbiot` is disconnected with `NOT_AUTHENTICATED` before any other message is read.
3. Any method before `system.hello` returns `NOT_AUTHENTICATED`; a `protocol` major version other than 1 returns `PROTOCOL_VERSION`.
4. Messages over 4 MB or not valid single-line JSON close the connection with a parse error.
5. Methods map 1:1 to tool-api §1; `tools.call` for read tools goes to `ActionService::call_read`, and write/destructive calls without a plan return `NEEDS_PLAN`.
6. Each connection's declared acting actor (per request `actor` field) is validated: local clients may declare `human`, `copilot`, `operator` or `coding_agent`; the declared type is enforced downstream.
7. Up to 20 concurrent clients; the 21st receives `RATE_LIMITED` and is closed.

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
Actor declarations are trusted only as far as operator-permissions allow: declaring `human` gives nothing beyond what the group membership already grants, and AI-declared requests can never confirm.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
