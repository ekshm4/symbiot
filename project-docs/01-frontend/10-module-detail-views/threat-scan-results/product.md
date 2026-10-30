# Product Spec: Threat Scan Results

**Section:** 01-frontend/10-module-detail-views · **Spec:** threat-scan-results
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Malware and rootkit results in one place: which engines are active, what was found, rootkit checks, on-demand scans and YARA rules.

## Problem
Threat Scan exposes scans, engines and rootkit checks, but only its alerts reached the App.

## Goals
- Engine status
- Findings with isolate/quarantine
- On-demand scans
- Rootkit check results
- Add YARA rules

## Non-goals
- Writing YARA rules in the App (import files)

## Behavior
1. An engines panel from `threat_scan.list_engines` shows hash lists, YARA (on/off, rule count) and ClamAV (connected or not found) in plain words.
2. The findings list shows `malware/info` events: program or file, matched rule or list, confidence, time, and Isolate / Quarantine file buttons that propose `quarantine.isolate_process` / `quarantine.quarantine_file` through ActionUI.
3. "Scan a file or folder" runs `threat_scan.scan_path`; "Scan this program" (also offered in the Services Tree) runs `threat_scan.scan_process`.
4. "Check for rootkits" runs `threat_scan.run_rootkit_check` and lists each check with passed or found and a plain explanation.
5. "Add YARA rules" picks a file and proposes `threat_scan.add_yara_rules`; compiler errors are shown with line numbers.
6. With nothing found: "No malware found. Last full check: <time>."

## Plain-language layer
- "No malware found. Last full check: <time>."
- "Symbiot found a program hiding from the system's process list. This is typical of rootkits."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `threat_scan.list_engines` | engines |
| `threat_scan.scan_path` | scan |
| `threat_scan.scan_process` | scan |
| `threat_scan.run_rootkit_check` | rootkit checks |
| `threat_scan.add_yara_rules` | via ActionUI |
| `quarantine.isolate_process` | via ActionUI |
| `quarantine.quarantine_file` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | isolate, quarantine, add rules |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Scan a file for malware` | threat_scan.scan_path |
| `Check for rootkits` | threat_scan.run_rootkit_check |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `DataTable`, `Button`, `RiskBadge`
- States to design: no findings, findings, scan running, engine missing, rules invalid
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
