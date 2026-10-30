# Product Spec: Saved Commands and Notebooks

**Section:** 01-frontend/06-terminal-and-coding-ui · **Spec:** saved-commands-and-notebooks
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0
**Decisions:** D-050 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
A library of saved commands and runnable notebooks, stored on this machine only, that fill in parameters and run as normal terminal blocks — Symbiot's local replacement for Warp Drive.

## Problem
People repeat the same commands and procedures. Warp solves this with Drive, which syncs to the cloud; Symbiot needs it locally, and anything run from it must stay under the same redaction and confirmation rules as typed commands.

## Goals
- Browse and search the library
- Save from a block with parameter suggestions
- Run as normal blocks, never silently
- Notebooks with Markdown and command cells
- Clear local-only labeling

## Non-goals
- Cloud sync or team sharing
- Scheduling commands (use cron)

## Behavior
1. A library panel (Ctrl+Shift+L, palette "Open saved commands") lists saved commands and notebooks with search, tag and workspace filters.
2. "Save command" on a terminal block pre-fills the title and suggests `{{params}}` for arguments that look variable (paths, hosts, numbers); the user accepts or edits each.
3. Running a saved command shows a form for its parameters, then puts the filled command in the terminal input; it runs only when the user presses Enter, as a normal block.
4. A notebook shows Markdown cells and command cells; "Run cell" runs one command cell as a normal block, and "Run all" runs cells in order and stops at the first non-zero exit.
5. Commands drafted by the Copilot and saved arrive tagged "Draft from Copilot" and follow the same Enter-to-run rule.
6. The panel always shows "Saved on this machine only · never synced" and offers Export and Import through file dialogs.
7. A save blocked by the secret check shows "This command contains what looks like a secret. Use a parameter instead." and highlights the text.

## Plain-language layer
- "Saved on this machine only · never synced"
- "This command contains what looks like a secret. Use a parameter instead."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `LibraryService` | store |
| `TerminalService` | run as blocks |
| `AiService` | Copilot drafts |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Open saved commands` | nav |
| `Save last command` | LibraryService.save |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `TerminalBlock`, `NotebookCell`, `Button`
- States to design: empty library, list, parameter form, notebook running, secret blocked
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
