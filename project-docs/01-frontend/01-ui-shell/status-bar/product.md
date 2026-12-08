# Product Spec: Status Bar

**Section:** 01-frontend/01-ui-shell · **Spec:** status-bar
**Contracts:** app-feature-interface@1.0.0, config-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
Always-visible status: capture state and latency for the active Agent, the local-only badge, AI model state, Kill Switch banner, theme toggle and Pro/Simple toggle.

## Problem
Users must always know Symbiot is working, whether data leaves the machine, and whether panic mode is on.

## Goals
- CAPTURING/PAUSED pill with pause/resume
- Latency per capability
- LocalBadge vs CLOUD
- Kill Switch banner on every screen
- Theme and view-mode toggles

## Non-goals
- Detailed metrics (modules-ui)

## Behavior
1. The pill shows CAPTURING (pulsing hot dot) or PAUSED (amber) from `system.status`; clicking offers pause/resume which proposes `capture.pause`/`capture.resume` via ActionUI.
2. Latency text shows `net <x> ms · proc <y> ms` from status metrics, updated at most once per second.
3. The badge shows "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE" when no cloud model is enabled and no remote Agent is connected; otherwise it shows which of those is active in amber.
4. When any connected Agent reports the Kill Switch engaged, a hot banner appears on every screen with a Turn off button (proposes `kill_switch.release`).
5. While capture is paused, the prototype banner "CAPTURE PAUSED — nothing is being recorded · resume from the indicator above" shows in data views.
6. Theme toggle cycles dark → light → system; Pro toggle switches `ui.view_mode`.
7. Disconnected Agent shows the pill as OFFLINE with reconnect status.
8. Amber badges appear while the Agent reports them: "DEEP INSPECTION ON · <n> apps", "ROUTE PROBES ON" and "CLOUD SOURCES ON"; each opens its settings screen (`deep-inspection-consent`, `route-probing-settings`, `cloud-integrations-settings`).

## Plain-language layer
- "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE"
- "Kill Switch on — internet is cut except the allowlist. [Turn off]"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.status` | capture/latency/kill switch |
| `capture.pause / capture.resume` | via ActionUI |
| `kill_switch.release` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | status of active and all agents |
| `ActionUI` | pause/resume/release |
| `ThemeService` | theme |
| `SettingsStore` | view mode |

## Provides to other sections
- `ThemeService`
- `Notifier` (toasts)

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ui.theme` | enum | `dark` | dark|light|system |
| `ui.view_mode` | enum | `simple` | simple|pro |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `StatusPill`, `LocalBadge`, `Toast`, `Toggle`
- States to design: capturing, paused, offline, kill switch on, cloud AI active, remote agent connected, deep inspection on, route probes on, cloud sources on
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
