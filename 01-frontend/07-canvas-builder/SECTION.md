# Section: 01-frontend/07-canvas-builder

**Formerly:** `app/07-canvas-builder` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The prototype's canvas: a live node graph of what the machine is made of (System, My App, Chrome, Video Call, Shell, Audio Out …), a palette to add components (Docker, Postgres, VPN, USB cam, Cron), drag-to-connect links with feedback, Copilot-drafted commands to wire components into capture, and node detail modals.

## Owns
- `app/src/features/canvas/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-014, D-030 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit`
- `mock-agent` + fixture `canvas/default.json`, `camera_mic`
- `mock-llm` for drafted commands

## Specs in this section (build order)
1. `node-graph/` — Render the machine as nodes and animated edges from live Agent data, with pan, zoom and selection.
2. `component-palette/` — "ADD COMPONENT →" palette with DOCKER, POSTGRES, VPN, USB CAM and CRON that places a new node and asks Copilot to draft how to wire it into capture.
3. `node-linking/` — Drag from a node's port onto another node to link them, with live feedback whether the connection is possible, and a link banner when established.
4. `drafted-commands/` — Cards where the Copilot (or template) proposes the exact `symbiot` command to wire a component, with its reason — and APPLY runs it only through a confirmed plan.
5. `node-detail-modal/` — Clicking a node or link opens details: path, capability, protocol, latency, notes and observer-drafted commands, with APPLY & CONNECT / CANCEL; media nodes open the video/audio editors.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `events.subscribe` | node-graph |
| `system_map.get_inventory` | node-graph |
| `config.set / system.set_module_enabled` | drafted-commands |
| `system.status` | node-detail-modal |

## Provides (services / exports for other sections)
- None

## Section budget
60 fps pan/zoom with 100 nodes and 200 animated edges; node badges update ≤ 1/s.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Default canvas matches the prototype layout and labels
- [ ] Adding DOCKER shows the drafted command and reason exactly like the prototype, and nothing runs until APPLY is confirmed
- [ ] Scroll to zoom, drag empty space to pan, drag a node's port onto another to connect

## Do not touch
- Media controls UI (01-frontend/08) — the canvas opens it
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
