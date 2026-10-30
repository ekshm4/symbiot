# Section: app/06-coding-agent

## Purpose
A Warp-style terminal and a Claude-Code-style coding agent inside the cockpit: command blocks with exit codes and timings, plain English routed to the AI, workspaces, file edits shown as diffs with checkpoints and undo, a sandbox for agent-run commands, and git — all watched by Symbiot's own security layer.

## Owns
- `app/src-tauri/src/terminal/`
- `app/src-tauri/src/workspace/`
- `app/src-tauri/src/sandbox/`
- `app/src/features/coding/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-shared/contracts/app-feature-interface.md` | 1.0.0 |
| `00-shared/contracts/terminal-protocol.md` | 1.0.0 |
| `00-shared/contracts/workspace-schema.md` | 1.0.0 |
| `00-shared/contracts/llm-provider-interface.md` | 1.0.0 |
| `00-shared/contracts/operator-permissions.md` | 1.2.0 |

Plus always: `00-shared/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-019, D-020, D-021, D-026, D-027 (all Proposed)

## Mocks used for standalone testing
- `app/src/testkit` (fake AiService with scripted coding responses)
- `mock-llm` script `coding_edit`
- Fixture workspace `workspaces/demo-app/`
- `mock-agent` (for dependency_scan.check_package and secret checks)

## Specs in this section (build order)
1. `terminal-blocks/` — A real terminal where each command and its output form a block with a header (time · output type · exit code · duration), secret redaction, and per-block actions.
2. `natural-language-routing/` — In the terminal input, commands run in the shell and plain English goes to the AI — automatically, with `!` and `#` to force either way.
3. `workspace/` — Open a project folder as a workspace the Coding Agent may work in, with allowed and denied paths, ignore rules and git info.
4. `coding-tools/` — The Coding Agent's tools (read, search, edit, create, run command, run tests, git status) and its task loop: plan → edit → test → report, in plain language.
5. `diff-and-checkpoints/` — Every code change is shown as a diff with a one-sentence explanation, applied only after approval, with a checkpoint before it so one click restores the previous state.
6. `sandbox/` — Run the Coding Agent's commands inside a bubblewrap sandbox: workspace writable, home read-only without secrets, no access to Symbiot's control socket, network per setting.
7. `git-integration/` — Show branch and changes, let the Coding Agent commit on a branch with a clear message, and check for secrets before any commit.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `config.set (modules.dependency_scan.roots / secret_scan.roots)` | workspace |
| `dependency_scan.check_package` | coding-tools |
| `secret_scan.scan_path` | git-integration |

## Provides (services / exports for other sections)
- `TerminalService` (open session, run block, subscribe) (terminal-blocks)
- `WorkspaceService` (workspace)

## Section budget
Terminal input latency < 16 ms; 10 MB of output per block without UI stalls (virtualized); sandbox start < 150 ms.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] A coding task on demo-app ("add input validation to the signup form and run the tests") completes with diffs shown, confirmations per Simple-mode rules, checkpoint created, and tests run in the sandbox
- [ ] The sandbox cannot read `~/.ssh`, `.env` files, or `/run/symbiot/symbiotd.sock` (verified)
- [ ] Terminal passes vttest basics and renders `ls`, `htop`, `vim`

## Do not touch
- Agent code
- Confirm dialogs (use ActionUI for Agent actions; coding changes use this section's own local approval flow described in diff-and-checkpoints)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
