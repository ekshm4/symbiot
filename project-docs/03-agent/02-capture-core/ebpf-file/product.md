# Product Spec: File Activity Capture

**Section:** 03-agent/02-capture-core · **Spec:** ebpf-file
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** Implements the 'fanotify-equivalent live hook' from the capability inventory

## Summary
Report file creation, modification, deletion, rename, permission changes and sensitive reads on watched paths, live and with the program responsible.

## Problem
File Watch (integrity monitoring) and Secret Scan need to know about file changes the moment they happen, and who made them.

## Goals
- Live events for watched path sets supplied by consumers
- Attribution to pid
- Rename with old and new path
- Permission/owner change events

## Non-goals
- Deciding which paths matter (File Watch, Secret Scan, self-protection provide path sets)
- Hashing and diffs (File Watch does that)

## Behavior
1. Consumers register path sets (`FileInterest{paths, recursive, kinds}`) through the capture handle; only matching events are emitted.
2. A create, modify (on close-after-write), delete, rename, chmod or chown under an interest produces the matching `file/*` event with path, pid and process name within 50 ms p99.
3. Rename events carry the new path in `file.path` and the old path in tag `renamed_from:<path>`.
4. Opens for read of paths marked `sensitive` in an interest produce `file/access` events.
5. Burst of more than 1,000 events/s on one directory is coalesced into one `file/change` per file per second with tag `coalesced`.
6. Watching works across bind mounts and new mounts appear without restart.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `file/creation` | create |
| `file/change` | modify, chmod, chown, rename |
| `file/deletion` | delete |
| `file/access` | sensitive read |

## Config
Under `[capture.file]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.file.enabled` | bool | `true` | — |
| `capture.file.max_marks` | int | `8192` | 256–65536 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
