# Product Spec: Response

**Section:** 03-agent/08-response-modules · **Spec:** response
**Contracts:** module-interface@1.1.0, tool-schema@1.0.0, action-schema@1.0.0
**Decisions:** D-017, D-039 (Proposed)

## Summary
The basic toolbox for acting on threats: block or unblock an IP or domain, stop a program, lock or unlock a user account, move a file to safe-keeping, restart a service.

## Problem
Alerts need concrete fixes; these are the ones users will click most.

## Goals
- Firewall block/unblock with expiry
- Process stop/kill
- Account lock/unlock
- Reversible file removal
- Service restart

## Non-goals
- Running anything automatically (D-017)
- Arbitrary shell commands (coding agent/terminal only)

## Behavior
1. `response.block_ip {ip|cidr, direction, duration?}` adds the address to the `symbiot_block` nftables set (with timeout when `duration` given) and returns an undo `response.unblock_ip`.
2. Blocking loopback, the configured DNS resolver, the default gateway, or a paired App's address is refused with `CONFLICT` and a plain reason.
3. `response.block_domain {domain}` resolves current A/AAAA records, blocks them with tag `domain:<name>`, and re-resolves every 10 min while active.
4. `response.stop_process {pid}` sends SIGTERM (write, not reversible) and `response.kill_process {pid}` sends SIGKILL (destructive); both refuse PID 1, symbiotd and kernel threads.
5. `response.lock_user {name}` locks the account password and expires it (`usermod -L -e 1` equivalent via direct shadow edit with backup) and kills its sessions only if `end_sessions: true`; undo `response.unlock_user` restores previous fields. Locking root or the last admin user is refused.
6. `response.remove_file {path}` moves the file into the quarantine store (never deletes), recording metadata; undo restores it.
7. `response.restart_service {unit}` restarts a systemd unit; `symbiotd.service` is refused.
8. Every tool supports `dry_run` and reports exactly what would change.

## Plain-language layer
- "Block 91.207.4.18 for 24 hours? Programs on this machine won't be able to reach it. You can undo this."
- Refusal: "I won't block your own DNS server — that would cut you off from the internet."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `response.block_ip` | write | yes | human, remote_human, operator |
| `response.unblock_ip` | write | yes | human, remote_human, operator |
| `response.block_domain` | write | yes | human, remote_human, operator |
| `response.list_blocks` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `response.stop_process` | write | no | human, remote_human, operator |
| `response.kill_process` | destructive | no | human, remote_human, operator |
| `response.lock_user` | write | yes | human, remote_human |
| `response.unlock_user` | write | yes | human, remote_human |
| `response.remove_file` | write | yes | human, remote_human, operator |
| `response.restart_service` | write | no | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `network/denied` | packets hitting symbiot blocks (sampled 1/s per rule) |
| `action/change` | via executor |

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
