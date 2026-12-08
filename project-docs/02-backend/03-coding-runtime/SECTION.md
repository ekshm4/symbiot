# Section: 02-backend/03-coding-runtime

**Formerly:** part of `app/06-coding-agent` (split in the rebuild; the terminal, NL routing and diff screens moved to `01-frontend/06-terminal-and-coding-ui`). The pre-split brief is kept in `00-foundation/archive/06-coding-agent-SECTION-before-split.md`.

## Purpose
The Claude-Code-style coding agent's engine on the App's Rust side: workspaces with protected paths, the plan → edit → test → report loop and its tools, a bubblewrap sandbox for every command the AI runs (no access to keys or to Symbiot's control socket), and git with a secret check before any commit.

## Owns
- `app/src-tauri/src/workspace/ (except `checkpoints.rs`, owned by `01-frontend/06-terminal-and-coding-ui`)`
- `app/src-tauri/src/sandbox/`
- `app/src-tauri/src/coding/ (task loop, coding tools, git)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/terminal-protocol.md` | 1.0.0 |
| `00-foundation/contracts/workspace-schema.md` | 1.0.0 |
| `00-foundation/contracts/llm-provider-interface.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-019, D-020, D-026, D-027 (all Proposed)

## Mocks used for standalone testing
- `app/src/testkit` (fake AiService with scripted coding responses, fake `TerminalService`)
- `mock-llm` script `coding_edit`
- Fixture workspace `workspaces/demo-app/`
- `mock-agent` (for dependency_scan.check_package and secret checks)

## Specs in this section (build order)
1. `workspace/` — Open a project folder as a workspace the Coding Agent may work in, with allowed and denied paths, ignore rules and git info.
2. `coding-tools/` — The Coding Agent's tools (read, search, edit, create, run command, run tests, git status) and its task loop: plan → edit → test → report, in plain language.
3. `sandbox/` — Run the Coding Agent's commands inside a bubblewrap sandbox: workspace writable, home read-only without secrets, no access to Symbiot's control socket, network per setting.
4. `git-integration/` — Show branch and changes, let the Coding Agent commit on a branch with a clear message, and check for secrets before any commit.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `config.set (modules.dependency_scan.roots / secret_scan.roots)` | workspace |
| `dependency_scan.check_package` | coding-tools |
| `secret_scan.scan_path` | git-integration |

## Provides (services / exports for other sections)
- `WorkspaceService` (workspace)

## Section budget
Sandbox start < 150 ms; workspace open with 50k files < 2 s (ignore rules applied).

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Runs standalone against the listed fakes and mocks
- [ ] A coding task on demo-app ("add input validation to the signup form and run the tests") completes with diffs shown, confirmations per Simple-mode rules, checkpoint created, and tests run in the sandbox
- [ ] The sandbox cannot read `~/.ssh`, `.env` files, or `/run/symbiot/symbiotd.sock` (verified)

## Do not touch
- Terminal UI, NL routing and diff screens (`01-frontend/06-terminal-and-coding-ui`)
- Agent code
- Confirm dialogs (use ActionUI for Agent actions)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
