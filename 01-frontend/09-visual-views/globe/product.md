# Product Spec: Globe

**Section:** 01-frontend/09-visual-views · **Spec:** globe
**Contracts:** app-feature-interface@1.0.0, event-schema@1.1.0, tool-api@1.1.0
**Decisions:** D-045 (Proposed, hop chain only)

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
LIVE TRAFFIC — GEOLOCATED BY IP / DNS: a globe with the home point and an arc to every destination this session, colored by Symbiot's verdict, where new connections visibly appear and routine ones stay calm. The side panel (endpoints, processes, detail) is `globe-panels`.

## Problem
Seeing where your machine talks is the most powerful view for non-coders — the "Wireshark + map" feeling — but it only works if first-time and flagged destinations stand out from hundreds of routine connections.

## Goals
- Globe with bundled world geometry
- Arcs from home colored by verdict
- New versus repeat connections visually distinct
- Live counters
- Legible under heavy traffic
- No network requests from the view

## Non-goals
- Street-level maps
- Online tiles
- Drawing routes that weren't measured

## Behavior
1. Home is shown from `enrichment.home_city` as a pulsing ring (not a dot), with the note "geoip is computed locally, no lookup leaves the machine".
2. A strip above the globe shows "<n> active connections · <n> unique destinations today · <n> flagged".
3. Each public destination this session has a dot and an arc from home, colored by its verdict from `destinations.list` (ok, watch, flagged) using the RiskBadge palette.
4. A new connection fades its dot in and draws its arc with the flow animation; the arc settles to a faint line while the connection is open and fades a few seconds after it closes; a destination already seen today shows a small "seen before" tick instead of the fade-in.
5. Private destinations are grouped as "local network" and not drawn as arcs.
6. Clicking a dot or arc selects that destination in `globe-panels`.
7. Above 150 simultaneous arcs, nearby arcs are bundled and a density ring around home replaces single arcs until the load drops.
8. With no GeoIP database, the map shows only home and the banner "Add a GeoIP database in Settings to see locations", while the panels keep working with IPs and ASNs.
9. With reduced motion, nothing fades or flows; marks appear at their final opacity.
10. World geometry is bundled (Natural Earth, public domain); the view performs no network requests.

## Plain-language layer
- "geoip is computed locally, no lookup leaves the machine"
- "Add a GeoIP database in Settings to see locations"
- "Waiting for the first connection…"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `events.subscribe (network)` | live connections |
| `geo.status` | home/geo availability |
| `destinations.list` | verdicts, first-today flag (added in the rebuild) |

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | active Agent |

## Provides to other sections
- Selected destination (selector `globe.selected`) read by `globe-panels`

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `RiskBadge`
- States to design: no traffic, live, flagged destination mid-animation (hero state), flood, geo DB missing, reduced motion
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
