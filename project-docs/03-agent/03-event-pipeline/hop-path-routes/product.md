# Product Spec: Hop-Path Routes (opt-in)

**Section:** 03-agent/03-event-pipeline · **Spec:** hop-path-routes
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.1.0, storage-api@1.1.0, config-schema@1.0.0
**Decisions:** D-045 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Optionally learn the route — the countries and networks traffic passes through — toward each new destination, once per destination, so the Globe can draw "RW → KE → RU" and flag unusual routes. Off by default, because it sends small probe packets.

## Problem
GeoIP says where a server is, not how traffic gets there, and a route through an unexpected country can be a warning sign. Finding the route needs active probing, which principle P1 says must be opt-in and visible.

## Goals
- Opt-in only, human-enabled
- One probe per new public destination, rate limited
- Hop countries from local GeoIP/ASN only
- Unusual-route signal feeding the destination verdict
- Always visible while on

## Non-goals
- Tracing every connection
- Continuous path monitoring
- Reverse DNS of hops
- Sending results anywhere

## Behavior
1. With `routes.enabled = false` (the default) no probe packet is ever sent and route fields are absent; the Globe shows destinations without a hop chain.
2. When enabled, each destination the known-destinations cache sees for the first time is queued for one route probe; a destination is probed again only after `routes.refresh_days`.
3. A probe sends UDP (or ICMP echo when `routes.method = icmp`) packets with increasing TTL up to 30 hops, at most `routes.max_probes_per_min` probes per minute for the whole machine, and its traffic is labeled as Symbiot's own (`symbiot_self`).
4. Each hop address is mapped to country and ASN with the local GeoIP/ASN databases only; silent hops are stored as `*`; the result is stored on the destination record as `route.hops[]` and a collapsed country chain `route.countries` (e.g. `RW → KE → RU`).
5. A route is marked `unusual` when it passes through a country that no earlier route to the same destination country used, or through a country in `routes.watch_countries`; an unusual route raises the destination verdict to at least `watch` and emits `network/info` tagged `route_unusual`.
6. Probes are skipped while the Kill Switch is engaged, while capture is paused, and on metered connections when `routes.skip_metered = true`.
7. Turning route probing on or off is a human-only config change, recorded in the audit log; while it is on, `system.status` reports `route_probes: on` so the App shows a "ROUTE PROBES ON" badge.

## Plain-language layer
- "Route probing is on: Symbiot sends a few small test packets once to each new server to see which countries your traffic passes through. None of your data is sent."
- "Traffic to this server passes through RW → KE → RU. That is unusual for servers in Russia from this machine."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `routes.status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `routes.get` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `routes.probe_now` | write | no (sends probes) | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `network/info` | unusual route found (tag `route_unusual`) |
| `configuration/change` | route probing turned on or off |

## Config
Under `[enrichment.routes]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `routes.enabled` | bool | `false` | — |
| `routes.method` | enum udp|icmp | `udp` | — |
| `routes.max_probes_per_min` | int | `6` | 1–60 |
| `routes.refresh_days` | int | `30` | 1–365 |
| `routes.skip_metered` | bool | `true` | — |
| `routes.watch_countries` | string[] (ISO codes) | `[]` | max 250 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Off by default (P1, P12). Probes carry no user data. Enabling is human-only; AI actors cannot change `routes.*`. Results never leave the machine. Needs a privacy review before D-045 is Accepted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
