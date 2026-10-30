# Product Spec: CLI Commands

**Section:** 03-agent/13-cli-and-packaging · **Spec:** commands
**Contracts:** tool-api@1.0.0, app-agent-protocol@1.0.0
**Decisions:** —

## Summary
A friendly command set over the Tool API with plain output by default and `--json` for scripts.

## Problem
Headless machines and power users need every capability without the App.

## Goals
- Status/events/alerts/scans/rules/profiles/kill switch commands
- Generic `tools call`
- Plain tables and `--json`
- Prototype commands

## Non-goals
- Interactive TUI dashboard (later)
- Talking to remote Agents (CLI is local-only in v1)

## Behavior
1. `symbiot status` prints capture state, latency, module health, kill switch, active profile and version in ≤ 15 lines.
2. `symbiot events tail [--where <cond>|--category <c>]` streams events as one line each: `HH:MM:SS  CATEGORY  process  summary`.
3. `symbiot alerts [list|show <id>|ack <id>|resolve <id>|false-positive <id>]` manages alerts; `show` prints what/why/todo then technical details.
4. `symbiot scan <config|vulns|secrets|deps|rootkit> [path]` runs the corresponding read tool and prints findings in plain language.
5. Prototype commands map to tools: `symbiot watch docker --socket <p> --events create,exec,net`, `symbiot capture device /dev/video2 --on-open --frame-delay 3`, `symbiot watch cron --user <u> --diff-crontab --on-run`; watch commands that change config create plans and print how to confirm.
6. `symbiot tools list` and `symbiot tools call <name> '<json>' [--dry-run]` expose every tool; write tools create a plan instead of executing.
7. `symbiot kill-switch on|off|status` and `symbiot pause|resume` exist as shortcuts.
8. Every command supports `--json` (machine output exactly matching contract shapes) and exits non-zero on errors with the error code name.
9. If the socket is missing or permission is denied, the CLI prints a plain fix ("Is symbiotd running? Try: sudo systemctl start symbiotd" / "Add yourself to the symbiot group: sudo usermod -aG symbiot $USER").

## Plain-language layer
- "Symbiot is protecting this machine. 0 alerts need you. Capture on · net 0.4 ms · proc 0.2 ms."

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
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
