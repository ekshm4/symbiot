# Product Spec: Modules View

**Section:** 01-frontend/08-feature-views · **Spec:** modules-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0, ml-dataset-and-model@1.0.0, rule-format@1.0.0, event-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
One place for every Agent module: health and on/off, scan results (config score, vulnerabilities, secrets, dependencies), USB devices, Kill Switch, health metrics — each in plain language with technical depth.

## Problem
Every capability needs a visible home and controls (P4).

## Goals
- Module list with health
- Per-module panels
- Run scans
- USB approvals
- Kill switch control

## Non-goals
- Deep per-module configuration forms beyond key settings (config via palette/Operator for the rest)

## Behavior
1. Module list shows name, plain description, state (running/off/stopped working) and dropped-event count in Pro.
2. Assessment panels show: config score ("24 of 31 checks passed"), vulnerabilities by severity with "Update" actions, secrets with fix actions, dependency findings — each finding opens details.
3. USB panel lists devices with Allow once / Always allow / Block for held devices (human only).
4. Kill Switch panel shows state, allowlist, and a large "Cut off the internet" button (via ActionUI).
5. Health panel shows disk, memory, load, temperature with thresholds.
6. Every panel has a "Run now" for its read scans.
7. Each module row opens its detail view in `01-frontend/10-module-detail-views` when one exists, and the config score card links to `compliance-view` when the compliance module is on.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system.modules / set_module_enabled` | list/toggle |
| `config_check.* / vuln_check.* / secret_scan.* / dependency_scan.* / usb_guard.* / kill_switch.* / health_probes.*` | panels |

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
- Components: `Panel`, `DataTable`, `Toggle`, `Button`, `RiskBadge`
- States to design: module off, degraded, failed, no findings, findings
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
