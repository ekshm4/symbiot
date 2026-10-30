# Product Spec: Compliance Mapping (single machine)

**Section:** 03-agent/06-assessment-modules · **Spec:** compliance-mapping
**Contracts:** module-interface@1.1.0, agent-internal-interfaces@1.0.0, event-schema@1.1.0, tool-schema@1.0.0, config-schema@1.0.0
**Decisions:** D-046 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Map Symbiot's own Config Check, Vuln Check and Secret Scan results for this one machine to common frameworks — NIST 800-53, PCI DSS v4, the HIPAA Security Rule, GDPR Article 32 and CIS Controls v8 — so a person can see which requirements this machine meets, without a central server.

## Problem
Wazuh offers compliance dashboards. Symbiot already has the underlying checks but no way to answer "does this machine meet PCI requirement 8.3?"

## Goals
- Mapping files in our own words (control IDs + one-line summaries)
- Per-framework report with evidence
- Honest gaps (`not_covered`)
- Export for the user's records

## Non-goals
- Certification or attestation claims
- Fleet-wide reports
- Copying CIS benchmark text or Wazuh mapping files (clean-room, P11)

## Behavior
1. Mapping files under `/usr/share/symbiot/compliance/*.yml` (shipped) and `compliance.mappings_dir` (user) map framework control IDs to lists of Symbiot check IDs from `config_check`, `vuln_check` and `secret_scan`; each file is validated at load and invalid files are reported by `compliance.list_frameworks` and skipped.
2. Shipped mappings cover NIST 800-53 (selected controls), PCI DSS v4 (selected requirements), HIPAA Security Rule technical safeguards, GDPR Art. 32 and CIS Controls v8 safeguard IDs, using control identifiers and Symbiot's own one-line summaries only.
3. `compliance.report {framework}` returns for each control: `met` (all mapped checks pass), `not_met` (any mapped check fails), `partial` (some mapped checks not applicable), or `not_covered` (no Symbiot check maps to it), with the mapped findings as evidence.
4. Every report carries the scope line "this machine only · based on Symbiot's checks · not a certification".
5. Reports recompute when a mapped check result changes (debounced 60 s) and emit `configuration/info` tagged `compliance_change` when a control's status changes.
6. `compliance.export {framework, format: json | markdown}` returns the full report for the App to save through a save dialog.

## Plain-language layer
- "PCI DSS: 18 of 26 mapped requirements met on this machine. This is a self-check, not a certification."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `compliance.list_frameworks` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `compliance.report` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `compliance.export` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `configuration/info` | a control's status changes (tag `compliance_change`) |

## Config
Under `[modules.compliance]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `frameworks_enabled` | string[] | `["nist-800-53","pci-dss-4","hipaa-security","gdpr-art32","cis-controls-8"]` | known ids only |
| `mappings_dir` | path | `/etc/symbiot/compliance.d` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Read-only module: runs no checks of its own and changes nothing. Mapping text is written by Symbiot (P11); CIS benchmark content is never bundled.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
