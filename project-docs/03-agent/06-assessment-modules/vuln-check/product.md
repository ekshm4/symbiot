# Product Spec: Vuln Check (known vulnerabilities in installed software)

**Section:** 03-agent/06-assessment-modules · **Spec:** vuln-check
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** D-040 (Proposed), D-034 (Proposed)

## Summary
Match installed operating-system packages against an offline vulnerability database and explain which ones have known security holes and how to fix them.

## Problem
Unpatched software is the most common way in; users can't read CVE lists.

## Goals
- Offline OSV-format data import
- Opt-in updates
- Distro-correct version comparison
- Findings with fixed version
- Plain summaries

## Non-goals
- Project-level packages (Dependency Scan)
- Installing updates (proposed via plans only)
- Distros outside D-040 coverage

## Behavior
1. `vuln_check.import_db` loads an OSV zip export for the detected ecosystem from a local file; `network.allow_feed_updates` enables weekly download.
2. Installed packages come from System Map's inventory; each package is compared using the ecosystem's version rules (dpkg for Debian/Ubuntu, rpmvercmp for Rocky/Alma, vercmp for Arch).
3. An affected package emits `vulnerability/info` with id, severity, CVSS base score when present, `fixed_in`, and a ≤ 200-character description.
4. On unsupported distros the module sets health `Degraded` with reason "not available for this system" and emits nothing.
5. Re-evaluation runs after DB import, after `package/*` events, and daily.
6. Findings are grouped per package; built-in rules alert per package at the highest severity (critical/high → ACT NOW if a fix exists, else WATCH).
7. `vuln_check.summary` returns counts by severity and the top 10 packages to update.

## Plain-language layer
- "<package> has <n> known security holes (worst: serious). An update fixes them. [Update] [Details]"
- Unsupported: "Vulnerability checks aren't available for this Linux distribution yet."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `vuln_check.import_db` | write | yes | human, remote_human, operator |
| `vuln_check.status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `vuln_check.list_findings` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `vuln_check.summary` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `vulnerability/info` | affected package |

## Config
Under `[modules.vuln_check]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `db_path` | path | `/var/lib/symbiot/osv` | — |
| `update_interval_days` | int | `7` | 1–30 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
