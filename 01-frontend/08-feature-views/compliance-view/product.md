# Product Spec: Compliance View

**Section:** 01-frontend/08-feature-views · **Spec:** compliance-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0
**Decisions:** D-046 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Show how this machine measures against NIST 800-53, PCI DSS, HIPAA, GDPR Art. 32 and CIS Controls, based on Symbiot's own checks — honest about gaps and clear that it is a self-check, not a certification.

## Problem
`compliance-mapping` produces the reports; people need to read them, follow evidence to the fix, and save a copy.

## Goals
- Headline per framework
- Control table with text status
- Evidence to fix
- Export
- Honest gaps

## Non-goals
- Certification language
- Editing mappings in the UI (files only)

## Behavior
1. A framework picker lists enabled frameworks; the headline reads "<framework>: <met> of <mapped> mapped requirements met on this machine" with the note "Self-check for this machine, based on Symbiot's checks. Not a certification."
2. The control table shows control ID, Symbiot's one-line summary, a status chip with text (MET, NOT MET, PARTIAL, NOT COVERED) and the evidence count.
3. Selecting a control lists its mapped findings; each opens the finding with its fix.
4. "Export report" calls `compliance.export` and saves JSON or Markdown through a save dialog.
5. NOT COVERED controls are shown (dimmed), never hidden, and the status filter includes them.
6. When the module is off, the view explains what it does and offers to turn it on through ActionUI (`system.set_module_enabled`).

## Plain-language layer
- "Self-check for this machine, based on Symbiot's checks. Not a certification."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `compliance.list_frameworks` | picker |
| `compliance.report` | table |
| `compliance.export` | save |
| `system.set_module_enabled` | turn on via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | enable module |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Open compliance` | nav |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Panel`, `Button`, `RiskBadge`
- States to design: module off, report, control selected, exporting
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
