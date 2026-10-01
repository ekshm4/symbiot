# Product Spec: Storage and Retention

**Section:** 01-frontend/11-settings · **Spec:** storage-and-retention
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, config-schema@1.0.0
**Decisions:** D-032 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
How much history Symbiot keeps on each machine and in the App, how much space it uses, and how to change or clear it.

## Problem
Retention is set in the Agent config and the App cache has limits, but no screen showed either.

## Goals
- Agent storage use
- Edit retention through ActionUI
- Disk-full state
- App local data sizes and clearing

## Non-goals
- Deleting individual events

## Behavior
1. Agent storage from `storage.stats`: events, alerts, audit, blobs and free space, next to the retention settings from `config.get`.
2. Editing retention (event days and GB, alert days, audit days) proposes `config.set` through ActionUI; audit below 90 days is rejected in the form.
3. When writes are paused because the disk is nearly full, a banner shows the plain alert text.
4. App local data shows cache and checkpoint sizes per Agent and workspace (`CacheService`) with Clear actions; saved commands are listed separately and never cleared by default.
5. The page explains: "Older events are deleted to stay within these limits. The audit log is always kept for at least 90 days."

## Plain-language layer
- "Older events are deleted to stay within these limits. The audit log is always kept for at least 90 days."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `storage.stats` | usage |
| `config.get` | retention values |
| `config.set` | retention via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | retention change |
| `CacheService` | App local data |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show storage` | nav |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `KeyValueList`, `Panel`, `Button`
- States to design: normal, disk nearly full, clearing local data
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
