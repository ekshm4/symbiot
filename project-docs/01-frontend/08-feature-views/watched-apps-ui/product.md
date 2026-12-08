# Product Spec: Watched Apps

**Section:** 01-frontend/08-feature-views · **Spec:** watched-apps-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0
**Decisions:** D-028 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
The starting point of Symbiot's Wireshark-style inspection: every app with network activity, whether Symbiot watches it, and whether deep inspection is on — with plain explanations of what each level means.

## Problem
The local proxy works per app (`traffic.enable_app`), but no screen lets a person choose which apps are watched or see their state.

## Goals
- App list with watch state
- Watch / stop watching through ActionUI
- Route to the consent screen for deep inspection
- Explain proxy failures and the QUIC limitation

## Non-goals
- Turning on deep inspection from a toggle (only the consent screen does that)
- Per-request detail (Traffic view)

## Behavior
1. The list shows apps with network activity (from `traffic.list_apps` and `network.process_rollup`) with state: Not watched · Watched · Deep inspection on · <n> bypassed domains.
2. "Watch this app" proposes `traffic.enable_app` and explains: "Symbiot will see which sites <app> talks to. Encrypted content stays private unless you turn on deep inspection."
3. "Stop watching" proposes `traffic.disable_app`.
4. "Turn on deep inspection" opens `deep-inspection-consent` for that app; there is no toggle for it here.
5. Each row shows requests today and last seen; clicking opens the Traffic view filtered to that app.
6. After a proxy failure the row shows "Symbiot's proxy stopped; <app> is working normally but isn't being watched. [Retry]".
7. A note explains: "For watched apps, Symbiot turns off QUIC so traffic uses HTTPS over TCP."

## Plain-language layer
- "Symbiot will see which sites <app> talks to. Encrypted content stays private unless you turn on deep inspection."
- "Symbiot's proxy stopped; <app> is working normally but isn't being watched. [Retry]"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `traffic.list_apps` | watch state |
| `traffic.enable_app` | via ActionUI |
| `traffic.disable_app` | via ActionUI |
| `network.process_rollup` | apps with activity |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | watch changes |
| `Navigator` | consent screen, Traffic view |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Watch an app's traffic` | traffic.enable_app |
| `Stop watching an app` | traffic.disable_app |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Button`, `RiskBadge`
- States to design: no apps, list, proxy failed, deep inspection on
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
