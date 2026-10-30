# Product Spec: Terminal Blocks

**Section:** 01-frontend/06-terminal-and-coding-ui · **Spec:** terminal-blocks
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** —

## Summary
A real terminal where each command and its output form a block with a header (time · output type · exit code · duration), secret redaction, and per-block actions.

## Problem
Prototype: `❯ ls -la ~/projects` → table output with `20:01:12 · table · exit 0 · 88 ms`; `env | grep AWS` with values "REDACTED BEFORE WRITE".

## Goals
- PTY sessions (App Rust side)
- Block segmentation via OSC 133
- Output kind detection
- Redaction
- Block actions (copy, explain, rerun)

## Non-goals
- Remote SSH session management UI (users can run ssh in the terminal)
- Tmux replacement features

## Behavior
1. Sessions open with the user's `$SHELL`; the App injects shell integration (bash, zsh, fish) emitting OSC 133 prompt/command markers.
2. Each command becomes a block with header `HH:MM:SS · <text|table|json> · exit <code> · <ms> ms`.
3. Output is detected as `table` when it has aligned columns with a header row (e.g. `ls -la`, `ps`), rendered as a DataTable with a raw toggle; `json` when it parses as JSON.
4. Secrets in output are masked in display and in stored blocks with "REDACTED BEFORE WRITE" markers; the raw value is never persisted.
5. Full-screen programs (vim, htop) switch the block to raw xterm mode until they exit.
6. Block actions: copy command, copy output, rerun, Explain (AiService), and open in details.
7. A failing command (non-zero exit) shows exit code in `--warn` and offers Explain.

## Plain-language layer
- "REDACTED BEFORE WRITE"
- Prompt placeholder: "run a command — or just say what you want"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `TerminalService` | implements |
| `AiService` | explain block |

## Provides to other sections
- `TerminalService` (open session, run block, subscribe)

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `TerminalBlock`, `TerminalInput`, `RedactedValue`, `DataTable`
- States to design: running, exit 0, exit ≠ 0, fullscreen, output truncated
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
