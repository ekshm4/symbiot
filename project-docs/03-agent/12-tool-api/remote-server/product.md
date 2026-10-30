# Product Spec: Remote Server (mTLS)

**Section:** 03-agent/12-tool-api · **Spec:** remote-server
**Contracts:** tool-api@1.1.0, app-agent-protocol@1.0.0, agent-internal-interfaces@1.0.0, auth-and-pairing@1.0.0
**Decisions:** D-018, D-023 (Proposed)

## Summary
Serve the same Tool API to paired Apps over TCP with mutual TLS and pinned certificates, with roles and the remote-operator switch.

## Problem
The Pi and VPS Agents must be reachable by the App safely, without a central manager.

## Goals
- mTLS listener
- Pinned client certs
- Roles owner/viewer
- Remote operator off by default
- Keepalive

## Non-goals
- NAT traversal/relay (use SSH/WireGuard)
- Public CA certificates

## Behavior
1. The TCP listener on `remote.port` starts only when `remote.listen = true` (set by first pairing); otherwise no port is open.
2. Clients must present a certificate whose SHA-256 fingerprint is in the paired-clients store; others are rejected during the TLS handshake.
3. TLS 1.3 only; no session resumption across restarts.
4. Requests from role `viewer` to anything but read tools/queries/subscriptions return `ROLE_FORBIDDEN`.
5. Requests declaring actor `operator` or `coding_agent` over remote are mapped to `remote_operator` and refused with `REMOTE_NOT_ALLOWED` unless `remote.remote_operator = true`.
6. Tools with `remote: false` in their descriptor return `REMOTE_NOT_ALLOWED`.
7. Three missed `system.ping` intervals (15 s each) close the connection.
8. Revoking a client closes its live connections within 1 s.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

## Config
Under `[remote]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `remote.listen` | bool | `false` | — |
| `remote.port` | int | `47443` | 1024–65535 |
| `remote.remote_operator` | bool | `false` | set only via CLI |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
