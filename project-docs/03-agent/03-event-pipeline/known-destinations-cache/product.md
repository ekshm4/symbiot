# Product Spec: Known-Destinations Cache

**Section:** 03-agent/03-event-pipeline · **Spec:** known-destinations-cache
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.1.0, storage-api@1.1.0, tool-schema@1.0.0
**Decisions:** D-006

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Keep one record per remote destination this machine talks to — where it is, who runs it, which programs use it, how often, and Symbiot's current verdict — so the Globe and alerts can tell a routine connection from a first-time one without re-deriving it from raw events.

## Problem
Enrichment tags every event on its own; nothing remembers that an address was already seen and judged. The Globe needs "first seen today" versus "seen 214 times · last 2 h ago", a per-destination verdict, and a place where a person's "Not a problem" sticks. Re-scanning the event store for this on every view is too slow and wasteful.

## Goals
- Per-destination aggregate updated live from network and DNS events
- Verdict from alerts, IOC hits and first-seen facts, with a human override
- Query tools for the Globe and the Services Tree
- Bounded size with safe eviction
- No network lookups of any kind

## Non-goals
- Reverse DNS, WHOIS or any active lookup (route probing is `hop-path-routes`, off by default)
- Per-connection history (that stays in the events store)
- Sharing destinations between machines

## Behavior
1. Every `network/connection` event to a public destination upserts a record keyed by destination IP with: first_seen, last_seen, times_seen (counted per new connection, not per packet), bytes out/in totals, geo country and city, ASN number and organisation, domains observed for that IP (from DNS Watch answers or TLS SNI seen by the same process within 5 minutes), and the set of programs (executable path + hash) that connected.
2. Private, loopback and link-local destinations are aggregated into one record per range labeled `local network` and are never returned as separate map points.
3. The computed verdict is `flagged` if an open ACT NOW alert or an IOC hit involves the destination; `watch` if an open WATCH alert involves it, or the destination is the first ever for that program in that country; `ok` otherwise.
4. A verdict set by a person through `destinations.set_verdict` overrides the computed verdict until a new ACT NOW alert involves the destination, which re-opens it and says so on the record.
5. Records persist in the pipeline's storage namespace, survive Agent restart, and are deleted by the hourly retention job when not seen for `destinations.max_age_days`.
6. When the table exceeds `destinations.max_records`, least-recently-seen `ok` records are evicted first; `flagged` records and records with a human verdict are never evicted before `destinations.max_age_days`.
7. `destinations.list {since?, verdict?, process?, country?, limit, cursor}` returns records sorted by last_seen descending; `destinations.get {ip}` returns one record with its programs, domains and verdict history.
8. Each change publishes a `destinations` update on the live subscription channel at most once per destination per second, marking whether it is a first sighting today so the Globe animates new and repeat connections differently.
9. A verdict change emits `network/info` tagged `destination_verdict_change` with old and new verdict and the actor, so the change is visible and audited.
10. Maintaining the cache adds < 20 µs p99 per network event and performs no network I/O (verified with the network namespace closed during tests).

## Plain-language layer
- Globe row badge: "first seen today" / "seen 214 times · last 2 h ago"
- "You marked this as not a problem on <date>."
- "New alert for this server — your earlier 'not a problem' no longer applies."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `destinations.list` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `destinations.get` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `destinations.set_verdict` | write | yes | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `network/info` | verdict of a destination changes (tag `destination_verdict_change`) |

## Config
Under `[enrichment]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `destinations.max_records` | int | `50000` | 1000–1000000 |
| `destinations.max_age_days` | int | `90` | 7–365 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Local only: domains come only from DNS answers and SNI the machine already produced, never from lookups. Records hold no payloads or headers. AI actors can read but never set a verdict. Follows P1, P2, P6.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
