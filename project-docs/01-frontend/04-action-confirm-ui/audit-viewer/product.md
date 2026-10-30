# Product Spec: Audit Viewer

**Section:** 01-frontend/04-action-confirm-ui · **Spec:** audit-viewer
**Contracts:** app-feature-interface@1.0.0, action-schema@1.0.0, operator-permissions@1.2.0, tool-api@1.1.0
**Decisions:** —

## Summary
A read-only timeline of everything done on each machine — who, what, result — with filters and chain verification.

## Problem
Trust needs proof, especially for AI actions.

## Goals
- Timeline
- Filters by actor/kind/time
- Verify chain
- Export view to JSON

## Non-goals
- Editing or deleting records (impossible by design)

## Behavior
1. Rows read "<time> · <who> · <what> · <result>" with AI actors showing the model.
2. Filters: actor type, kind, time range, text; paging 100 per page.
3. "Verify" runs `audit.verify` and shows ✓ or the first broken record in hot color.
4. There are no edit or delete controls.
5. Export saves the filtered records as JSON via a save dialog.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `audit.query` | timeline |
| `audit.verify` | verify |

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
- Components: `DataTable`, `Button`
- States to design: empty, verified, broken chain
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
