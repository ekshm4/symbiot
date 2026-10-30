# Product Spec: File Changes

**Section:** 01-frontend/10-module-detail-views · **Spec:** file-changes-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
File integrity monitoring made readable: a timeline of changes to important files, who changed them, what changed, and the watched-path list.

## Problem
File Watch records hashes, diffs and the acting program, but the App had no screen for them beyond alert cards.

## Goals
- Change timeline
- Before/after detail with diff
- Manage watched paths
- Re-check everything on demand

## Non-goals
- Editing files
- Restoring files (use Quarantine or backups)

## Behavior
1. A timeline from `file_watch.get_changes` shows path, change type, acting program, time, a "package manager" tag when applicable, and a RiskBadge when an alert exists.
2. Selecting a change shows before/after hashes, owner and mode changes, and the redacted diff from `file_watch.get_diff`, or "No diff: binary file or over 64 KB".
3. The watched paths panel (`file_watch.list_paths`) marks built-in paths; "Add path" proposes `file_watch.add_path` (paths under /proc, /sys, /dev are rejected with the reason) and "Remove" (`file_watch.remove_path`) is offered for user-added paths only.
4. "Check everything now" runs `file_watch.baseline_scan` and shows added, changed and missing counts with progress.
5. Filters: path prefix, program, change type, and "Hide package manager changes" (on by default).

## Plain-language layer
- "<Program> changed <file>."
- "No diff: binary file or over 64 KB"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `file_watch.get_changes` | timeline |
| `file_watch.get_diff` | detail |
| `file_watch.list_paths` | paths |
| `file_watch.add_path` | via ActionUI |
| `file_watch.remove_path` | via ActionUI |
| `file_watch.baseline_scan` | check now |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | path changes |
| `AiService` | Explain on a change |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show file changes` | nav |
| `Watch a folder` | file_watch.add_path |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `DiffView`, `KeyValueList`, `Button`
- States to design: empty, timeline, change selected, scan running
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
