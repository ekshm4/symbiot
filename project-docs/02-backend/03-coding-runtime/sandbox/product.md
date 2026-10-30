# Product Spec: Sandbox for Agent-Run Commands

**Section:** 02-backend/03-coding-runtime · **Spec:** sandbox
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** D-019 (Proposed)

## Summary
Run the Coding Agent's commands inside a bubblewrap sandbox: workspace writable, home read-only without secrets, no access to Symbiot's control socket, network per setting.

## Problem
An AI running commands must not be able to read keys or control Symbiot itself (D-019).

## Goals
- bubblewrap profile
- Secret paths hidden
- No symbiotd socket
- Network toggle
- Run on host with confirm

## Non-goals
- Containers/VMs
- Sandboxing the user's own terminal sessions

## Behavior
1. Agent-run commands execute under `bwrap` with: workspace bind read-write, `$HOME` read-only, tmpfs over `~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gcloud`, `~/.kube`, and workspace deny paths; `/run/symbiot` not mounted.
2. Network is allowed only if `coding.sandbox_network` is true (default true); when false, the sandbox has a private network namespace.
3. If bubblewrap is missing, the agent refuses to run commands and shows how to install it; "Run on host" remains available per command with confirmation.
4. "Run on host" is offered per command, requires confirmation, and is labeled clearly in the block header.
5. The sandbox cannot connect to the symbiotd socket (test asserts ENOENT).

## Plain-language layer
- "Commands the AI runs are sandboxed: it can change your project, but can't see your keys or change Symbiot."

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
| `coding.sandbox` | enum | `bubblewrap` | bubblewrap|host |
| `coding.sandbox_network` | bool | `true` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `TerminalBlock`
- States to design: sandboxed, host (confirmed), bwrap missing
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
