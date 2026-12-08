# Product Spec: Threat Intel Lists

**Section:** 01-frontend/10-module-detail-views · **Spec:** threat-intel-lists
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Manage the known-bad and allow lists Symbiot checks everything against: import files, see and update opt-in feeds, remove lists, and look up any address, domain or hash.

## Problem
Threat Intel and the lookup service expose list management and lookups, but no screen used them.

## Goals
- All lists at a glance
- Import and remove
- Feeds with honest network labeling
- Lookup box
- Edit allow lists

## Non-goals
- Hosting or sharing lists

## Behavior
1. All lookup lists (`lookups.list`, `threat_intel.list_feeds`) show name, kind (IP, domain, URL, hash), entries, source and date.
2. "Import list" picks a file and proposes `threat_intel.import_list`; the result shows valid and invalid counts.
3. The feeds panel shows each feed's last and next update and the note "Feed updates send requests to <host>"; "Update now" (`threat_intel.update_feeds`) appears only when feed updates are allowed.
4. "Remove list" proposes `threat_intel.remove_list` through ActionUI.
5. A lookup box sends an IP, domain or hash to `threat_intel.lookup` and shows which lists contain it.
6. Allow lists such as `dns_allow` are editable through `lookups.update`.

## Plain-language layer
- "Feed updates send requests to <host>"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `lookups.list` | lists |
| `lookups.update` | allow lists via ActionUI |
| `threat_intel.list_feeds` | feeds |
| `threat_intel.import_list` | via ActionUI |
| `threat_intel.update_feeds` | via ActionUI |
| `threat_intel.remove_list` | via ActionUI |
| `threat_intel.lookup` | lookup box |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | list changes |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Look up an address or hash` | threat_intel.lookup |
| `Import a threat list` | threat_intel.import_list |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Panel`, `Button`
- States to design: no lists, lists, feeds disabled, import result
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
