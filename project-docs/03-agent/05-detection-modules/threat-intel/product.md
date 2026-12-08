# Product Spec: Threat Intel

**Section:** 03-agent/05-detection-modules · **Spec:** threat-intel
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** D-034 (Proposed)

## Summary
Keep local lists of known-bad IPs, domains, URLs and file hashes, imported from files or opt-in feeds, and flag any event that touches them.

## Problem
The Globe and Traffic views show where the machine talks; comparing that against known-bad lists turns a map into a warning system.

## Goals
- Import from files (CSV, plain lists, JSON)
- Opt-in feed updates
- Populate lookup lists
- Match network/DNS/process events
- Show list provenance

## Non-goals
- Uploading anything to intel services
- Paid feed integrations

## Behavior
1. `threat_intel.import_list` accepts a local file of IPs/CIDRs, domains, URLs or SHA-256 hashes (one per line, CSV with a named column, or JSON array), validates entries, and loads them into a lookup list named `ioc_<name>` with source and date.
2. Invalid lines are skipped and counted; the import result reports valid/invalid counts.
3. With `network.allow_feed_updates = true`, configured feed URLs are fetched at their interval over HTTPS; the UI marks that outbound feed traffic as Symbiot's own.
4. Every `network/connection`, `dns/protocol` and `process/start` (hash) is checked against `ioc_*` lists; a hit emits `malware/info` tagged `ioc:<list>` with the matched indicator.
5. Built-in rule: IOC hit on outbound connection or DNS → ACT NOW with suggested `response.block_ip`; hash hit → ACT NOW with `quarantine.isolate_process`.
6. `threat_intel.lookup` returns which lists contain a given indicator.
7. Lists over 5 million entries are rejected to protect memory.

## Plain-language layer
- "<Program> connected to <ip>, which is on the known-bad list '<list>'. Block it now."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `threat_intel.list_feeds` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `threat_intel.import_list` | write | yes | human, remote_human, operator |
| `threat_intel.update_feeds` | write | yes | human, remote_human |
| `threat_intel.remove_list` | write | yes | human, remote_human |
| `threat_intel.lookup` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `malware/info` | IOC match |

## Config
Under `[modules.threat_intel]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `feeds` | [{name, url, kind, interval_h}] | `[] (examples documented, disabled)` | max 20 |
| `max_entries_per_list` | int | `5000000` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Feed fetching obeys `network.allow_feed_updates`; fetch requests carry no machine identifiers.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
