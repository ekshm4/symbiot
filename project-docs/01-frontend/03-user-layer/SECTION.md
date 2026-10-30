# Section: 01-frontend/03-user-layer

**Formerly:** `app/03-user-layer` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Where people meet what Symbiot found: alert cards that say what happened, why it matters and what to do; risk labels; a technical details view that hides nothing; the live event stream; and first-run onboarding. This is the bridge between security engineering and non-coders.

## Owns
- `app/src/features/user-layer/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/alert-schema.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-013, D-025 (Proposed), D-031 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit`
- `mock-agent` scenarios: `sysupd_exfil`, `quiet_day`, `aws_env_leak`, `flood`, `disk_full`

## Specs in this section (build order)
1. `alert-cards/` — An inbox of alerts where each card leads with one plain sentence, a risk label and one primary action, with Explain and Not a problem always available.
2. `plain-summaries/` — Render alert and event text for humans consistently: names instead of numbers, friendly program names, relative times, and the three-question structure everywhere.
3. `risk-levels/` — Show FYI / WATCH / ACT NOW consistently with color, text and counts, and summarize the machine's overall state in one line.
4. `details-view/` — One click from any alert or event shows the full technical evidence: raw fields, rule id and version, MITRE techniques with names, process lineage, detector score, and the evidence events.
5. `event-stream-view/` — The live 'LOCAL PIPELINE — LIVE' view: a streaming, filterable list of events captured to storage (redacted first), with today's count and quick filters.
6. `onboarding/` — A short first run: confirm Symbiot is protecting this machine, pick Simple or Pro, optionally add an AI model (or skip), and see the first safe checks — no configuration required.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `alerts.query / alerts.subscribe` | alert-cards |
| `alerts.set_status` | alert-cards |
| `alerts.get / events.query` | details-view |
| `mitre.lookup` | details-view |
| `events.subscribe / events.query` | event-stream-view |
| `system.status` | onboarding |
| `config_check.get_score / secret_scan.list_findings / alerts.query` | onboarding |

## Provides (services / exports for other sections)
- `formatPlain` helpers exported for other sections (via user-layer FeatureModule utilities) (plain-summaries)

## Section budget
Alert list of 1,000 items scrolls at 60 fps (virtualized); event stream renders 1,000 events/s input without dropping UI frames (throttled display, full table available).

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] The `sysupd_exfil` alert renders exactly the plain text from alert-schema §3 with Block it / Explain / Not a problem
- [ ] A reviewer with no security background can answer 'what happened / what do I do' for 5 fixture alerts (usability script in tech spec)

## Do not touch
- Confirmation UI (01-frontend/04)
- AI internals (use AiService)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
