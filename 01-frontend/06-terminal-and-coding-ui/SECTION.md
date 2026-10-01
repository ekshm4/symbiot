# Section: 01-frontend/06-terminal-and-coding-ui

**Formerly:** part of `app/06-coding-agent` (split in the rebuild; the workspace, coding tools, sandbox and git code moved to `02-backend/03-coding-runtime`). The pre-split brief is kept in `00-foundation/archive/06-coding-agent-SECTION-before-split.md`.

## Purpose
The Warp-style terminal the user sees: command blocks with exit codes and timings, plain English routed to the AI, code changes shown as diffs with one-click undo, and a local library of saved commands and notebooks — all watched by Symbiot's own security layer.

## Owns
- `app/src-tauri/src/terminal/ (PTY sessions and shell integration; kept with terminal-blocks because the block model and the PTY are one unit)`
- `app/src-tauri/src/workspace/checkpoints.rs (checkpoint files for diff-and-checkpoints; the rest of `workspace/` belongs to `02-backend/03-coding-runtime`)`
- `app/src/features/coding/`
- `app/src/features/saved-commands/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/terminal-protocol.md` | 1.0.0 |
| `00-foundation/contracts/workspace-schema.md` | 1.0.0 |
| `00-foundation/contracts/llm-provider-interface.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-020, D-021, D-026, D-050 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit` (fake AiService with scripted coding responses, fake `WorkspaceService`)
- `mock-llm` script `coding_edit`
- Fixture workspace `workspaces/demo-app/`

## Specs in this section (build order)
1. `terminal-blocks/` — A real terminal where each command and its output form a block with a header (time · output type · exit code · duration), secret redaction, and per-block actions.
2. `natural-language-routing/` — In the terminal input, commands run in the shell and plain English goes to the AI — automatically, with `!` and `#` to force either way.
3. `diff-and-checkpoints/` — Every code change is shown as a diff with a one-sentence explanation, applied only after approval, with a checkpoint before it so one click restores the previous state.
4. `saved-commands-and-notebooks/` — Save commands and runnable notebooks locally, fill in parameters, and run them as normal blocks — a local-only replacement for Warp Drive.

## Agent tools called
None directly.

## Provides (services / exports for other sections)
- `TerminalService` (open session, run block, subscribe) (terminal-blocks)

## Section budget
Terminal input latency < 16 ms; 10 MB of output per block without UI stalls (virtualized).

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Terminal passes vttest basics and renders `ls`, `htop`, `vim`
- [ ] A saved notebook runs every cell as a normal block, with redaction applied

## Do not touch
- Workspace, coding tools, sandbox and git code (`02-backend/03-coding-runtime`)
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
