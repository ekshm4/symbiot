# Product Spec: Diffs, Approval and Checkpoints

**Section:** 01-frontend/06-terminal-and-coding-ui · **Spec:** diff-and-checkpoints
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** D-026 (Proposed)

## Summary
Every code change is shown as a diff with a one-sentence explanation, applied only after approval, with a checkpoint before it so one click restores the previous state.

## Problem
Non-coders can't read diffs; everyone needs undo.

## Goals
- DiffView with plain explanation
- Approve/reject per file or change set
- Checkpoint before apply
- Restore

## Non-goals
- Merge conflict resolution UI

## Behavior
1. Each FileEdit shows its explanation above a unified/side-by-side diff (toggle).
2. In Simple mode every change set needs approval; in Pro mode the user may enable "auto-apply edits inside the workspace" (commands still confirm).
3. A checkpoint of all touched files is saved before apply; the change set records its id.
4. "Undo" restores the checkpoint after a confirmation; files changed since by the user trigger a warning listing them.
5. Rejected change sets are kept in the task history as rejected.

## Plain-language layer
- "Undo these changes? Your files go back to how they were at 14:02."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `coding.confirm_every_write` | bool | `true (Simple)` | — |
| `coding.auto_apply_pro` | bool | `false` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DiffView`, `ConfirmDialog`, `Button`
- States to design: proposed, applied, rejected, reverted
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
