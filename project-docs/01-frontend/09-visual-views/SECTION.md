# Section: 01-frontend/09-visual-views

**Formerly:** `app/09-visual-views` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The views that make Symbiot feel like a cockpit: the Globe (live traffic geolocated locally), the Services tree (process hierarchy with anomaly flags and quarantine), the River (a flowing timeline of activity) and the Core (the 'Symbiot local observability core' overview).

## Owns
- `app/src/features/visual/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.1.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-006, D-014; D-045 (Proposed, hop chain only)

## Mocks used for standalone testing
- `app/src/testkit`
- `mock-agent` scenarios: `globe_session`, `sysupd_exfil`, `quiet_day`, `flood`

## Specs in this section (build order)
1. `globe/` — LIVE TRAFFIC — GEOLOCATED BY IP / DNS: a globe with the home point and arcs to every endpoint this session, colored by state, with an endpoint list.
2. `services-tree/` — PROCESS HIERARCHY — BACKGROUND SERVICES (PARENT → CHILD): a live tree with pid and CPU, flags for unsigned or anomalous programs, and a quarantine action.
3. `river/` — A flowing timeline where each category of activity (network, camera, mic, commands, agent runs, self-audit) is a lane, and events drift past — alerts glow.
4. `core/` — The SYMBIOT — LOCAL OBSERVABILITY CORE overview: the local core in the middle (SQLITE · ON-DEVICE · YOURS) with its inputs (network, camera, mic, commands, agent runs, self-audit) and outputs (redaction, sqlite, features, isolation forest, anomalies) as clickable pills.
5. `globe-panels/` — The Globe's side panel: endpoints with history, programs with verdict lines, and a detail view with WHY FLAGGED, actions and the hop chain when measured. *(new in the rebuild)*

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `events.subscribe (network)` | globe |
| `geo.status` | globe |
| `system_map.get_process_tree` | services-tree |
| `alerts.query` | services-tree |
| `quarantine.isolate_process` | services-tree |
| `events.subscribe / events.query` | river |
| `system.status` | core |
| `ml.list_models` | core |
| `destinations.list / get / set_verdict` | globe, globe-panels |
| `network.process_rollup / process_destinations` | globe-panels, services-tree |
| `routes.get` | globe-panels |
| `response.block_ip` | globe-panels |
| `threat_scan.scan_process` | services-tree |
| `response.stop_process / kill_process` | services-tree |

## Provides (services / exports for other sections)
- None

## Section budget
Globe 60 fps with 500 endpoints on integrated GPU (30 fps floor on a Pi-class display); all views degrade to static when motion is off.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Globe shows the fixture cities with correct positions and states
- [ ] No network request is made by these views (map data bundled)
- [ ] With `mock-agent` scenario `sysupd_exfil`, the flagged destination is visibly distinct from repeat traffic and the PROCESSES tab names the program

## Do not touch
- Enrichment (Agent)
- Shared components

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
