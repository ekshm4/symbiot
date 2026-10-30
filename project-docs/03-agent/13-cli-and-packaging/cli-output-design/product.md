# Product Spec: CLI Output Design

**Section:** 03-agent/13-cli-and-packaging · **Spec:** cli-output-design
**Contracts:** tool-api@1.0.0, app-agent-protocol@1.0.0, alert-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Define exactly what every `symbiot` command prints — a plain sentence first, aligned tables, colors that fall back to text, and a fix hint on every error — so a Pi or VPS reached only over SSH gets the same clarity as the App.

## Problem
On a headless machine the CLI is the whole interface. `commands` defines what each command does; nothing yet defines how the output reads for a non-coder or behaves in scripts.

## Goals
- Plain first line on every command
- Risk labels readable without color
- Stable table layout
- Actionable errors
- Plans that never run silently
- Clean `--json`

## Non-goals
- An interactive TUI dashboard (later)
- Localization (later)

## Behavior
1. `symbiot status` starts with "Symbiot is protecting this machine. <n> alerts need you. Capture on · net <x> ms · proc <y> ms." and prints at most 14 more lines: modules (running / degraded / off, naming degraded ones), kill switch, active profile, Agent integrity, probes attached, version.
2. Agent integrity prints as "Agent integrity: OK" or "Agent integrity: CHECK NOW — <reason>" within the first 3 lines whenever a `self_tamper` alert is open.
3. Risk levels print as `[ACT NOW]`, `[WATCH]` and `[FYI]`; color is added only when stdout is a TTY and `NO_COLOR` is unset, and the bracketed text is always present.
4. `symbiot alerts show <id>` prints three labeled lines (What happened / Why it matters / What to do), then a `Technical details` block with rule id, MITRE technique and key fields.
5. Tables fit the terminal width, truncate long cells with `…`, and never wrap inside a column; `--wide` turns truncation off.
6. Every error prints one plain sentence, the error code name, and a line starting with "Try:" (e.g. "Try: sudo systemctl start symbiotd").
7. Commands that create a plan print numbered steps with `DESTRUCTIVE` tags and end with "Confirm with: symbiot plans confirm <id>"; nothing runs until that command is given.
8. `--json` output matches the contract types exactly and contains no color codes or plain-language decoration.

## Plain-language layer
- "Symbiot is protecting this machine. 0 alerts need you. Capture on · net 0.4 ms · proc 0.2 ms."
- "Agent integrity: CHECK NOW — something changed /etc/symbiot/symbiotd.toml at 03:12"
- "Try: sudo usermod -aG symbiot $USER"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Output never prints secret values (all data arrives redacted from the Agent). Follows P2, P6, P7.

## Design references
Terminal only. Colors map to design tokens: `--hot` → red, `--warn` → yellow, `--ok` → cyan (ANSI 16-color fallbacks).

## Open questions
None.
