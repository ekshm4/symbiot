# Product Spec: Coding Tools and Task Loop

**Section:** 02-backend/03-coding-runtime · **Spec:** coding-tools
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** D-026, D-027 (Proposed)

## Summary
The Coding Agent's tools (read, search, edit, create, run command, run tests, git status) and its task loop: plan → edit → test → report, in plain language.

## Problem
Non-coders should be able to ask for a change and get it done safely; developers want Claude-Code-like help watched by Symbiot.

## Goals
- Tool set
- Task loop with visible plan
- Tests after edits
- Plain summary of changes
- Package installs checked first

## Non-goals
- Running with root privileges
- Editing outside the workspace

## Behavior
1. Tools: `read_file`, `search` (ripgrep-style), `list_dir`, `propose_edit` (returns a ChangeSet), `run_command` (sandboxed block), `run_tests` (detected command), `git_status`, `git_diff`.
2. The task shows its plain plan (3–7 steps) before editing and updates step states live.
3. Edits are only ever proposed as ChangeSets; applying follows diff-and-checkpoints rules.
4. Commands run in the sandbox as terminal blocks with `plan_step` references; each needs confirmation per Simple/Pro rules.
5. Before any package install command (npm/pip/cargo add/install), the agent calls `dependency_scan.check_package` for each package and shows the result in the confirmation (D-027).
6. On completion, the task writes a plain summary: what changed, why, how it was tested, and anything left to do.

## Plain-language layer
- "I changed 2 files to check the email format before sign-up. Tests pass (14/14). You can undo this with one click."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `dependency_scan.check_package` | pre-install check |

## Services used
| Service | Use |
|---|---|
| `AiService` | coding role |
| `WorkspaceService` | files |
| `TerminalService` | commands |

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
- Components: `PlanView`, `TerminalBlock`, `DiffView`
- States to design: planning, editing, testing, awaiting approval, done, failed
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
