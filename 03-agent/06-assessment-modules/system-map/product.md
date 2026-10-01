# Product Spec: System Map (inventory)

**Section:** 03-agent/06-assessment-modules · **Spec:** system-map
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Keep a live inventory of the machine — hardware, OS, packages, network interfaces, listening ports, processes, users, services and kernel modules — updated from live events, with history of what changed.

## Problem
Vulnerability checks, the Services view and the Canvas all need an accurate picture of what's on the machine right now.

## Goals
- Snapshot + diffs
- Live updates from events
- Process tree for Services view
- Ports and services
- Package list with owning package lookup

## Non-goals
- Remote inventory sync
- Hardware sensors beyond basics (Health Probes)

## Behavior
1. A full snapshot at start collects: CPU, memory, disks, OS release, kernel, hostname, interfaces+IPs, listening ports with process, users/groups, systemd services with state, loaded kernel modules, installed packages (dpkg/rpm/pacman).
2. Changes are applied incrementally from events (`process/*`, `network/start|end`, `package/*`, `device/*`) and a 6-hour re-snapshot; differences are emitted as `host/change` or `package/installation|deletion`.
3. `system_map.get_process_tree` returns parent→child tree with pid, name, user, CPU%, and flags (unsigned, anomaly-flagged) for the Services view.
4. `system_map.owning_package {path}` returns the package owning a file or `null`.
5. `system_map.get_diff {since}` returns added/removed/changed items by category.
6. Inventory state is emitted as `event.kind: state` items only on change, never re-emitted wholesale.

## Plain-language layer
- Services view labels: "<service> · running · started by systemd"
- Diff: "Since yesterday: 3 packages added, 1 new listening port (:22 · sshd)"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `system_map.get_inventory` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `system_map.get_process_tree` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `system_map.list_ports` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `system_map.list_packages` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `system_map.owning_package` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `system_map.get_diff` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `host/info` | snapshot items (state) |
| `host/change` | inventory changes |
| `package/installation|deletion` | package changes |

## Config
Under `[modules.system_map]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `resnapshot_hours` | int | `6` | 1–168 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
