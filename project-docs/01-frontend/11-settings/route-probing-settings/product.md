# Product Spec: Route Probing

**Section:** 01-frontend/11-settings · **Spec:** route-probing-settings
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, config-schema@1.0.0
**Decisions:** D-045 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
The one place to turn route probing on or off — the opt-in feature that sends small test packets to learn which countries traffic passes through — with an honest explanation and its limits.

## Problem
`hop-path-routes` is off by default and human-only. It needs a clear switch that explains what leaves the machine, plus its few settings.

## Goals
- Plain explanation before enabling
- Human-only switch through ActionUI
- Rate, refresh and watch-country settings
- Current status

## Non-goals
- Probing a chosen address on demand from here (the Globe detail offers `routes.probe_now`)

## Behavior
1. The view shows `routes.status`: off, or on with probes sent today, queue length and the last unusual route found.
2. Before the switch it explains: "Route probing sends a few small test packets once to each new server to see which countries your traffic passes through. None of your data is sent. Probes stop while the Kill Switch is on."
3. Turning it on or off proposes `config.set` for `enrichment.routes.enabled` through ActionUI as a human-only change; AI roles see the status but no switch.
4. Advanced settings (probe method, probes per minute, refresh days, skip metered connections, watch countries) are edited in the same form within their config limits.
5. While on, the status bar shows "ROUTE PROBES ON", which opens this view.

## Plain-language layer
- "Route probing sends a few small test packets once to each new server to see which countries your traffic passes through. None of your data is sent. Probes stop while the Kill Switch is on."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `routes.status` | status |
| `config.get` | current settings |
| `config.set` | enrichment.routes.* via ActionUI (human only) |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | switch and settings |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Turn route probing on or off` | opens this view |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Human-only change (P2, P3); explains outbound activity before it starts (P1). Follows P6.

## Design references
- Components: `Panel`, `Toggle`, `Slider`, `Button`
- States to design: off, on, kill switch pausing probes, AI viewing (no switch)
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
