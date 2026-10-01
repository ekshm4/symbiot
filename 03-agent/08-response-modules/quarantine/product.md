# Product Spec: Quarantine

**Section:** 03-agent/08-response-modules · **Spec:** quarantine
**Contracts:** module-interface@1.1.0, tool-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

## Summary
Isolate a suspicious program or file without destroying evidence: freeze the program, cut its network, lock the file away — and release it if it was a false alarm.

## Problem
Killing a process destroys evidence and deleting files is irreversible; users need a safe middle ground (prototype: "⚠ MALICIOUS · QUARANTINE").

## Goals
- Freeze + network-isolate a process
- Quarantine a file reversibly
- List and release
- Purge (destructive)

## Non-goals
- Memory dumping / forensics
- Quarantining kernel threads or symbiotd

## Behavior
1. `quarantine.isolate_process {pid}` moves the process and its descendants into a dedicated cgroup `symbiot.quarantine/<id>`, freezes it (cgroup v2 freezer) and drops all its network traffic via an nftables `socket cgroupv2` rule.
2. `quarantine.release_process {id}` unfreezes it, removes the network rule and returns it to its original cgroup.
3. `quarantine.quarantine_file {path}` moves the file to `/var/lib/symbiot/quarantine/<id>` with mode 000, records original path, owner, mode, hash and xattrs, and leaves nothing at the original path.
4. `quarantine.restore_file {id}` restores the exact path, owner, mode and xattrs; if the path now exists, it restores alongside with suffix `.restored` and says so.
5. `quarantine.purge {id}` (destructive, irreversible) securely deletes a quarantined file.
6. Quarantined processes survive Agent restart as frozen; quarantine state is persisted and re-applied at start.
7. Isolating PID 1, symbiotd, or a kernel thread is refused.

## Plain-language layer
- "Isolate <program>? It will be paused and cut off from the network. Nothing is deleted. You can release it later."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `quarantine.isolate_process` | write | yes | human, remote_human, operator |
| `quarantine.release_process` | write | yes | human, remote_human |
| `quarantine.quarantine_file` | write | yes | human, remote_human, operator |
| `quarantine.restore_file` | write | yes | human, remote_human |
| `quarantine.list` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `quarantine.purge` | destructive | no | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `process/change` | isolated/released |
| `file/deletion` | quarantined (tag `quarantined`) |

## Config
Under `[modules.quarantine]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `store_max_gb` | float | `5` | 0.1–100 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
