# Product Spec: Process ↔ Network Rollup

**Section:** 03-agent/03-event-pipeline · **Spec:** process-network-rollup
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.1.0, tool-schema@1.0.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Keep a live per-program rollup of network activity — connections, destinations, bytes and the mix of ok / watch / flagged destinations — so the Globe's Processes tab and the Services Tree can say "Chrome · 45 connections · all clean" without scanning raw events.

## Problem
People think in programs, not IP addresses. "Which program is talking to something odd?" is the first question after an alert, and today it needs a full event query plus a join with inventory.

## Goals
- Rollup per running process and per executable
- Plain verdict line per program
- Query tools and a live channel
- Bounded memory

## Non-goals
- Bandwidth accounting or traffic shaping
- Historic reports beyond the session window (use events)
- Per-connection detail (that is the Traffic view)

## Behavior
1. For each running process (pid + start time) and each executable (hash) the rollup keeps: open connections, total connections in the window, unique destinations, bytes out/in, and destination counts by verdict from the known-destinations cache.
2. Rollups of exited processes stay queryable for `rollup.keep_exited_min` minutes, then fold into their executable's totals.
3. The verdict line is `flagged` if any destination is flagged, `watch` if any is watch, otherwise `clean`, and names the worst destination and the reason (e.g. "new country for this program").
4. `network.process_rollup {pid?, exe_hash?, window_min}` returns rollups sorted by connection count; `network.process_destinations {pid | exe_hash}` returns that program's destinations with their verdicts.
5. Rollup changes are published on the live subscription channel at most once per second per process.
6. At most `rollup.max_processes` entries are tracked; the oldest exited entries are dropped first and running processes are never dropped.
7. Symbiot's own processes (symbiotd, symbiot-mediad, the App and its sandbox) carry `self: true` so views can label them as Symbiot.

## Plain-language layer
- "Chrome · 45 connections · all clean"
- "update-helper · 1 connection · flagged: new country for this program"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `network.process_rollup` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `network.process_destinations` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
None.

## Config
Under `[enrichment]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `rollup.keep_exited_min` | int | `30` | 1–1440 |
| `rollup.max_processes` | int | `5000` | 100–100000 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Derived only from events already stored; adds no new capture. Follows P1, P6.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
