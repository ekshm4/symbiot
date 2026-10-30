# Product Spec: Services Tree

**Section:** 01-frontend/09-visual-views · **Spec:** services-tree
**Contracts:** app-feature-interface@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
PROCESS HIERARCHY — BACKGROUND SERVICES (PARENT → CHILD): a live tree with pid and CPU, flags for unsigned or anomalous programs, and a quarantine action.

## Problem
Prototype services view with "⚠ MALICIOUS · QUARANTINE".

## Goals
- Tree from system_map
- Flags
- Quarantine via ActionUI
- Search

## Non-goals
- Full process manager (kill/renice beyond Response tools)

## Behavior
1. The tree shows name, sub-description, pid and CPU% for each process (e.g. init · session leader; NetworkManager · dbus · wifi/wg0; symbiotd · capture daemon · eBPF).
2. Processes with open ACT NOW alerts show "⚠ MALICIOUS · QUARANTINE" (when detector confirms malware) or "⚠ ANOMALY" otherwise.
3. QUARANTINE proposes `quarantine.isolate_process` via ActionUI.
4. Footer: "malicious modules are flagged locally by the isolation forest on process + network features — the LLM explains, it never kills a process on its own."
5. Tree refreshes at most once per second and keeps expansion state.
6. Any process with active connections shows a network sub-line from `network.process_rollup`: connection count and a RiskBadge for its worst destination (e.g. "12 connections · all clean").
7. Each row's menu offers Scan this program (`threat_scan.scan_process`), Stop program (`response.stop_process`) and Force stop (`response.kill_process`, destructive), all through ActionUI.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system_map.get_process_tree` | tree |
| `alerts.query` | flags |
| `quarantine.isolate_process` | via ActionUI |
| `network.process_rollup` | network sub-line (added in the rebuild) |
| `threat_scan.scan_process` | scan from row menu |
| `response.stop_process / kill_process` | via ActionUI |

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `RiskBadge`, `Button`
- States to design: loading, live, flagged, network sub-line
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
