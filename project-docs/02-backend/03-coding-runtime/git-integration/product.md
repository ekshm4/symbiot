# Product Spec: Git Integration

**Section:** 02-backend/03-coding-runtime · **Spec:** git-integration
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** —

## Summary
Show branch and changes, let the Coding Agent commit on a branch with a clear message, and check for secrets before any commit.

## Problem
Coding tasks should end in clean, reviewable commits — and never leak keys (Secret Scan synergy).

## Goals
- Status and diff
- Task branches
- Commit with generated message
- Pre-commit secret check
- No push without explicit request

## Non-goals
- Pull request creation (later)
- Rewriting history

## Behavior
1. The agent works on a branch `symbiot/<task-slug>` unless the user chooses the current branch.
2. Before any commit, staged content is scanned with `secret_scan.scan_path` (via Agent) or the local detector fallback; findings block the commit with a plain message.
3. Commit messages follow `<type>: <summary>` plus a body listing what changed and why; the user can edit before committing.
4. `git push` is never run unless the user asks explicitly, and then requires confirmation.
5. Git operations use the user's git config and credentials only outside the sandbox with confirmation.

## Plain-language layer
- "I didn't commit because a secret key was found in config.js. Remove it first. [Show]"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `secret_scan.scan_path` | pre-commit check |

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
- Components: `DiffView`, `Button`
- States to design: clean, dirty, secret found, committed
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
