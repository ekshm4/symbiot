# Product Spec: Confirm Dialogs

**Section:** 01-frontend/04-action-confirm-ui · **Spec:** confirm-dialogs
**Contracts:** app-feature-interface@1.0.0, action-schema@1.0.0, operator-permissions@1.2.0, tool-api@1.1.0
**Decisions:** D-026, D-030 (Proposed)

## Summary
The moment of consent: a dialog that says what will happen, whether it can be undone, who asked, and — for AI-proposed steps — what data led to the proposal.

## Problem
Non-coders can't judge commands; the dialog must make the consequence and reversibility unmistakable.

## Goals
- Plain what/undo text
- Destructive styling and deliberate confirm
- AI provenance and cited captured data
- Dry-run preview button

## Non-goals
- Bulk confirming destructive steps

## Behavior
1. The dialog shows: title "<Verb> <object>?", "What will happen: <description>", "Can I undo it? Yes, with one click | No", requester, and the technical line in Pro view.
2. Destructive steps use `--hot` styling, the confirm button is not the default focus, and Enter does not confirm.
3. If the Agent reports the step's tool supports dry run, a "Preview" button shows the dry-run result before confirming.
4. For steps proposed by an AI actor, a "Why the AI suggested this" section shows its reasoning and marks any cited captured content as "from captured data (untrusted)".
5. "Confirm all remaining safe steps" is offered only when ≥ 2 non-destructive steps are pending and never includes destructive steps.
6. In Simple mode with the coding agent (D-026), file-write confirms show the plain diff explanation.

## Plain-language layer
- "Delete 6 Docker images? What will happen: frees 4.2 GB. Can I undo it? No. [Delete images] [Cancel]"
- "from captured data (untrusted)"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `actions.confirm` | confirm |
| `tools.call (dry_run)` | preview |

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
- Components: `ConfirmDialog`, `Button`, `Modal`
- States to design: non-destructive, destructive, preview loading, preview result, AI-proposed
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
