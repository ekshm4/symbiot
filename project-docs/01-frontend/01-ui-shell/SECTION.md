# Section: 01-frontend/01-ui-shell

**Formerly:** `app/01-ui-shell` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The frame of the App: a custom Warp-style window with its own title bar, tabs and view navigation, a command palette that can run anything, the status bar (capture, latency, AI, theme, local-only badge), the shared component library, and the state architecture every view plugs into.

## Owns
- `app/src-tauri/src/window/`
- `app/src/shell/`
- `app/src/ui/ (shared component library + Storybook stories)`
- `app/src/state/ (store root + slice registry)`
- `app/src/theme/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-003, D-025 (Proposed), D-033 (Proposed), D-043 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit` (fake services, fake feature modules)
- `00-foundation/mocks/mock-agent.md` for status data

## Specs in this section (build order)
1. `window-and-titlebar/` — A frameless Tauri window with Symbiot's own title bar: wordmark, project switcher slot, tabs slot, status slot and window buttons — draggable and resizable like a native window.
2. `navigation-and-tabs/` — Top-level tabs for the views registered by feature modules (PIPELINE, GLOBE, TRAFFIC, SERVICES, PRIVACY, CORE, RIVER, CANVAS…), canvas sub-modes (DATA, TRAINING, RULES), and a 'jump to section' menu.
3. `command-palette/` — A Warp-style palette (Ctrl+K) that searches and runs every command and every Agent tool, and accepts plain-English requests that go to the AI.
4. `status-bar/` — Always-visible status: capture state and latency for the active Agent, the local-only badge, AI model state, Kill Switch banner, theme toggle and Pro/Simple toggle.
5. `design-system-components/` — Build the shared component library from `design/component-library.md` with the prototype's look, both themes, accessibility and Storybook stories.
6. `ui-state-architecture/` — One Zustand store root where each view owns its own slice and exposes selectors; no view reads another's internal state.
7. `agent-health-strip/` — A thin strip under the title bar that answers "is Symbiot itself OK?" — integrity, probes, modules, capture, storage, unexpected stops. *(new in the rebuild)*

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `tools.list` | command-palette |
| `system.status` | status-bar |
| `capture.pause / capture.resume` | status-bar |
| `kill_switch.release` | status-bar |
| `alerts.query (tag self_tamper)` | agent-health-strip |
| `events.query (agent/start unclean_stop)` | agent-health-strip |
| `storage.stats` | agent-health-strip |

## Provides (services / exports for other sections)
- `Navigator` service (navigation-and-tabs)
- `CommandRegistry` service (command-palette)
- `ThemeService` (status-bar)
- `Notifier` (toasts) (status-bar)

## Section budget
Cold start to interactive < 1.5 s on a mid laptop; idle CPU < 1%; App RSS < 250 MB with 5 views open; 60 fps scrolling and palette.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Every component in `design/component-library.md` exists with a Storybook story in dark and light themes
- [ ] Window drag, resize edges, minimize/maximize/close work on GNOME (Wayland + X11) and KDE
- [ ] A `self_tamper` alert from `mock-agent` turns the health strip to "integrity at risk" within 1 s and it cannot be dismissed

## Do not touch
- Feature views' internals (they register via FeatureModule)
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
