# Product Spec: Pairing and Client Management

**Section:** 03-agent/12-tool-api · **Spec:** pairing-and-auth
**Contracts:** auth-and-pairing@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Pair a new App with this Agent using a one-time code shown by the CLI, store trusted client certificates with roles, and list or revoke them.

## Problem
Remote trust must be set up simply by non-experts yet be as strong as SSH keys.

## Goals
- One-time pairing codes
- Certificate exchange
- Lockout on brute force
- List/revoke

## Non-goals
- Passwords
- Cloud-assisted pairing

## Behavior
1. `symbiot pair --role owner|viewer` (root) generates an 8-character code from the alphabet `23456789ABCDEFGHJKMNPQRSTUVWXYZ`, valid 10 minutes, single use, and prints address, port and the Agent certificate fingerprint (first 16 hex chars grouped).
2. A pairing request over TLS carrying a valid code and a client certificate stores the certificate fingerprint, a client name and the role, then consumes the code.
3. Five wrong codes within 10 minutes lock pairing for 15 minutes and emit an `authentication/info` WATCH event.
4. The Agent's own certificate (ECDSA P-256, 10-year) is generated on first pairing and stored under `/var/lib/symbiot/keys/`.
5. `symbiot clients list` shows name, role, fingerprint, paired date and last seen; `symbiot clients revoke <id>` removes trust immediately.
6. Pairing and revocation write audit records.

## Plain-language layer
- CLI: "Pairing code: 7KQ4-M9TX (valid 10 minutes). In Symbiot App choose Add machine and enter it. Agent fingerprint: 3F2A 91C0 …"
- "Too many wrong codes. Pairing is locked for 15 minutes."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `pairing.list_clients` | read | — | human, remote_human |
| `pairing.revoke_client` | write | no | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `authentication/start` | client paired |
| `authentication/info` | failed pairing, lockout, revocation |

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Pairing code generation is root-only via CLI; there is no tool to create codes (so no AI or remote client can pair new clients).

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
