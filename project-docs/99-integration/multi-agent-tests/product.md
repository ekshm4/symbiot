# Product Spec: Multi-Agent Tests

**Section:** 99-integration · **Spec:** multi-agent-tests
**Contracts:** agent-internal-interfaces@1.0.0, app-feature-interface@1.0.0, tool-api@1.1.0, app-agent-protocol@1.0.0, event-schema@1.0.0, alert-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

## Summary
Prove the prototype's fleet-of-one-cockpit works: one App connected to this machine, a Raspberry Pi and several VPS at once, with pairing, projects and aggregation.

## Problem
D-005 promised several directly-connected Agents; it must actually work over real mTLS.

## Goals
- Pairing over real mTLS
- Three Agents at once
- Project switching and aggregation
- Per-Agent plans
- Resilience to one dropping

## Non-goals
- A central manager (explicitly not built)

## Behavior
1. An App pairs with a remote Agent using a real code from `symbiot pair`, over mTLS with pinned certs, and rejects a wrong fingerprint.
2. Three Agents (local, an aarch64 'pi' VM, a 'vps' VM) connect simultaneously and appear as projects with correct node counts.
3. Aggregated project view merges alerts and events tagged by machine; switching to one machine scopes all views to it.
4. A plan created in aggregated mode targets exactly one Agent and is confirmed and audited on that Agent only.
5. Killing the 'vps' Agent shows OFFLINE within 5 s, leaves the others working, and it recovers on restart.
6. A remote viewer-role App is read-only end to end; enabling remote-operator on one Agent is required before its Operator can propose there.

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
