# Product Spec: System Inventory

**Section:** 01-frontend/10-module-detail-views · **Spec:** system-inventory-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
What this machine is made of, live: hardware, OS, network interfaces, listening ports and the programs behind them, installed packages, users, services and kernel modules — and what changed since a chosen time.

## Problem
System Map keeps a full inventory (Wazuh's syscollector equivalent), but only the process tree reached the App; ports, packages and change history had no screen.

## Goals
- Inventory by category
- Listening ports with owning program
- Packages with search and 'which package owns this file'
- What changed since a time

## Non-goals
- Installing or removing packages
- Changing services (Response tools do that through plans)

## Behavior
1. Tabs show the inventory from `system_map.get_inventory` by category: Hardware, OS, Network, Ports, Packages, Users, Services, Kernel modules.
2. The Ports tab (`system_map.list_ports`) lists listening ports with protocol, address, program and user, and marks ports that are reachable from outside this machine.
3. The Packages tab (`system_map.list_packages`) lists installed packages with version and source, links to Vuln Check findings for each, and has a box "Which package owns this file?" backed by `system_map.owning_package` ("not from any package" when none).
4. "What changed" (`system_map.get_diff {since}`) shows added, removed and changed items by category since a chosen time (1 h, 24 h, 7 days, custom).
5. Search filters every tab.

## Plain-language layer
- "Port 5432 is open to other machines on your network (postgres)."
- "/usr/local/bin/tool is not from any package."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `system_map.get_inventory` | tabs |
| `system_map.list_ports` | ports |
| `system_map.list_packages` | packages |
| `system_map.owning_package` | owner lookup |
| `system_map.get_diff` | what changed |

## Services used
| Service | Use |
|---|---|
| `Navigator` | Vuln Check findings |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show system inventory` | nav |
| `Which package owns this file` | system_map.owning_package |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Tabs`, `DataTable`, `KeyValueList`
- States to design: loading snapshot, inventory, diff, not from any package
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
