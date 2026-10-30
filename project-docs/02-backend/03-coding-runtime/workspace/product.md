# Product Spec: Workspaces

**Section:** 02-backend/03-coding-runtime · **Spec:** workspace
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** —

## Summary
Open a project folder as a workspace the Coding Agent may work in, with allowed and denied paths, ignore rules and git info.

## Problem
The coding agent needs clear boundaries on what it can see and change.

## Goals
- Open/recent workspaces
- Deny paths always enforced
- Ignore rules
- Context size management

## Non-goals
- Multi-root workspaces in v1

## Behavior
1. Opening a folder creates a Workspace per contract with default deny paths (`.env*`, `**/*.pem`, `**/*.key`, `**/id_*`, `.git/**` for writes).
2. Denied files are never read into model context; attempts are shown as "skipped (protected file)".
3. Files matched by `.gitignore` and default ignores (node_modules, target, .venv, dist) are excluded from search and context.
4. The workspace panel shows root, branch, dirty state and protected-file count.
5. Workspaces are reported to the local Agent (`dependency_scan`/`secret_scan` roots) with user consent once per workspace.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `config.set (modules.dependency_scan.roots / secret_scan.roots)` | add workspace to scans via ActionUI |

## Services used
| Service | Use |
|---|---|
| `WorkspaceService` | implements |
| `ActionUI` | scan roots change |

## Provides to other sections
- `WorkspaceService`

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`
- States to design: no workspace, open, dirty
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
