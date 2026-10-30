# Product Spec: MITRE ATT&CK Tagging

**Section:** 03-agent/03-event-pipeline · **Spec:** mitre-tagging
**Contracts:** rule-format@1.0.0
**Decisions:** —

## Summary
Ship an offline copy of MITRE ATT&CK technique and tactic names, validate IDs used in rules, and let views show readable names.

## Problem
Engineers expect ATT&CK IDs; non-coders need them explained; wrong IDs in rules would mislead both.

## Goals
- Bundled ATT&CK Enterprise data (IDs, names, tactics)
- Rule validation of IDs
- `mitre.lookup` tool

## Non-goals
- Full ATT&CK content (descriptions, mitigations) — IDs and names only
- Coverage heat-maps (App may build later)

## Behavior
1. `data/mitre/enterprise.json` contains technique/sub-technique IDs, names and tactic IDs generated from MITRE's official STIX release, with the release version recorded.
2. A rule referencing an unknown technique or tactic ID fails validation with the unknown ID named.
3. `mitre.lookup` returns name and tactics for a list of IDs; unknown IDs return `null` entries.
4. The attribution notice required by MITRE's terms is included in the bundle and in `symbiot --version --licenses`.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `mitre.lookup` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
