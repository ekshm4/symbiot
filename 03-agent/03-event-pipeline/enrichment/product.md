# Product Spec: Enrichment

**Section:** 03-agent/03-event-pipeline · **Spec:** enrichment
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** D-034 (Proposed)

## Summary
Add context the producer can't know: GeoIP and ASN for IPs, IOC and allow-list matches, private-network labels, and 'first seen' facts about programs, destinations and domains.

## Problem
"91.207.4.18" means nothing to a person or a rule; "a program you rarely run connecting to a new server in Sofia" does.

## Goals
- Local GeoIP/ASN
- Lookup lists (IOC, allow) as `LookupService`
- First-seen facts
- No network lookups

## Non-goals
- Downloading GeoIP/IOC data (Threat Intel and D-034 handle imports)
- Reverse DNS lookups (would leak queries)

## Behavior
1. Public destination IPs get `destination.geo.*` and `destination.as.*` from local MaxMind-format databases in `/var/lib/symbiot/geo/` when present; missing DBs leave fields absent and set status `geo: unavailable`.
2. Private, loopback and link-local IPs get `destination.geo.city_name: "local network"` and no lookup.
3. The home location for the Globe is derived from the machine's public IP only if the user sets it or allows `network.allow_feed_updates`; otherwise the user picks a city (no lookup leaves the machine).
4. `LookupService` holds named lists (ip, cidr, domain, hash, string); `in_list` checks are O(1) average (domains support suffix match).
5. Events are tagged `first_seen:process`, `first_seen:destination_for_process`, `first_seen:domain`, `first_seen:country` using persistent bloom-filter-backed sets with 90-day decay.
6. Enrichment adds < 50 µs p99 per event.
7. Tool `lookups.update` replaces or appends a list atomically and records the actor in audit.

## Plain-language layer
- Globe footer: "home · <city> · set by you · geoip is computed locally, no lookup leaves the machine"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `lookups.list` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `lookups.update` | write | yes (previous version kept) | human, remote_human, operator |
| `geo.status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
None.

## Config
Under `[enrichment]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `enrichment.geo_dir` | path | `/var/lib/symbiot/geo` | — |
| `enrichment.home_city` | string | `(unset)` | — |
| `enrichment.first_seen_days` | int | `90` | 7–365 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
