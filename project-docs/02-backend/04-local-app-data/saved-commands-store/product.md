# Product Spec: Saved Commands Store

**Section:** 02-backend/04-local-app-data · **Spec:** saved-commands-store
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0
**Decisions:** D-050 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Store saved commands and notebooks on this machine only — never synced — with parameters, tags and version history, and serve them to the terminal UI through `LibraryService`.

## Problem
Warp Drive keeps reusable commands and notebooks, but syncs them to a cloud service. Symbiot needs the same convenience without anything leaving the machine (P1).

## Goals
- Local SQLite library, mode 0600
- Parameterized commands and notebooks
- Version history for notebooks
- Secret check on save and import
- File export/import instead of sync

## Non-goals
- Cloud sync or team sharing
- Running commands (the terminal does that)

## Behavior
1. Saved items live in `~/.local/share/symbiot/library.db` (SQLite, file mode 0600); the store makes no network requests and has no sync feature.
2. A saved command has a title, a command template with `{{param}}` placeholders, parameter definitions (name, description, default, optional allowed values), tags, created/updated times and an optional workspace id.
3. A notebook is an ordered list of cells, each Markdown text or a command template; each save keeps a version, the last `library.max_versions` versions are kept, and any version can be restored.
4. Saving runs the same redaction detector as terminal blocks over command text and default values; a detected secret blocks the save and returns the reason and the position.
5. Export writes one `.symbiot-notebook.json` or `.md` file chosen through a save dialog; import validates the format and runs the secret check again before storing.
6. `LibraryService` (list, get, save, delete, versions, restore, export, import) is exposed over Tauri IPC; the webview never opens the database file itself.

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
| `TerminalService` | shared redaction detector |

## Provides to other sections
- `LibraryService` (list, get, save, delete, versions, restore, export, import)

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `library.max_versions` | int | `20` | 1–200 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Local-only store (P1). Secret check before write (P6). File mode 0600. No IPC call returns more than the requested item.

## Design references
- Components: `Panel`
- States to design: empty library, saved, secret blocked, import invalid
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
