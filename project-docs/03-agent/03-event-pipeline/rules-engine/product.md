# Product Spec: Rules Engine

**Section:** 03-agent/03-event-pipeline · **Spec:** rules-engine
**Contracts:** rule-format@1.0.0, alert-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** D-029, D-037 (Proposed)

## Summary
Load, validate and evaluate every rule (built-in and user) against the event stream, with correlation windows, dedup and suppression, producing alerts and label candidates — one engine for everything.

## Problem
Detection logic from many modules plus the user's own Rules view must run in one consistent place, with one alert shape and plain summaries.

## Goals
- Rule format v1 parser + validator
- Fast evaluation
- Correlation (count/distinct in window)
- Dedup by group key
- Suppression
- Label candidates
- Hot reload

## Non-goals
- ML scoring (03-agent/11 emits `ml` events; rules turn them into alerts)
- Rule editing UI (App)
- Executing actions (never)

## Behavior
1. Rules load from `/usr/share/symbiot/rules/*.yml` (read-only built-ins) and `/etc/symbiot/rules.d/*.yml`; a rule failing validation is disabled and listed in `rules.list` with its error.
2. Each stored event is evaluated against all enabled rules; matching is indexed by `event.category` so non-matching categories are not evaluated.
3. A match in `alert` mode creates an alert per `alert-schema`, with summaries rendered from templates; missing template fields render as `unknown`.
4. If an open alert with the same `group.key` exists, it is updated (`group.count`+1, evidence appended up to 100) instead of creating a new alert.
5. Correlation rules fire once when `count_gte` (or distinct count) is reached within `window` per `group_by` tuple, then re-arm after the window passes; correlation state is capped at 100k tuples (LRU).
6. A match in `label_candidate` mode stores a suggestion `{event_id, label, rule_id}` for 03-agent/11 and never writes a training label.
7. A rule's `suppress` conditions, when matched, prevent the alert and increment a suppressed counter visible in `rules.get`.
8. When the triggering event has `event.category = ml`, the alert gets `detector.type: ml`, `detector.id/version` from `ml.model.version`, and `ml.score/threshold` copied.
9. Saving, enabling or deleting rules takes effect within 2 s without restart; AI-authored rules are saved with `enabled: false`.
10. With 500 rules and 5,000 events/s, evaluation stays under 30% of one core.

## Plain-language layer
- Rules list: "<name> — <description> · matched <n> times this week"
- Invalid rule: "This rule has a problem and is turned off: <error>"

## Technical layer
`rules.test` runs a rule against the last N stored events and returns matches without creating alerts.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `rules.list` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `rules.get` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `rules.validate` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `rules.test` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `rules.save` | write | yes (previous version kept) | human, remote_human, operator |
| `rules.set_enabled` | write | yes | human, remote_human |
| `rules.delete` | destructive | no | human, remote_human |
| `alerts.set_status` | write | yes | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `(alerts)` | per alert-schema |
| `agent/error` | rule runtime error |

## Config
Under `[rules]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `rules.max_correlation_tuples` | int | `100000` | 1000–1000000 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
