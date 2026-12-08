# Product Spec: Blocks and Quarantine Vault

**Section:** 01-frontend/10-module-detail-views · **Spec:** blocks-and-quarantine-vault
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Everything Symbiot has blocked, isolated, locked or moved away — in one place, with who asked, why, and a safe way to undo it — plus manual response actions.

## Problem
Response and Quarantine tools act from alerts, but there was no screen to see what is currently blocked or quarantined, undo it, or take an action by hand.

## Goals
- Active blocks with undo
- Locked accounts with unlock
- Quarantine with release, restore and purge
- Response history
- Manual actions through ActionUI

## Non-goals
- Acting without ActionUI
- Editing nftables directly

## Behavior
1. The Blocks tab lists `response.list_blocks`: address or domain, direction, reason or alert link, expiry and who asked; "Unblock" proposes `response.unblock_ip`.
2. Locked accounts (from audit records of `response.lock_user` without a later unlock) are listed with "Unlock" (`response.unlock_user`).
3. The Quarantine tab lists `quarantine.list`: isolated programs and quarantined files with original path, hash, time and reason; "Release" (`quarantine.release_process`) and "Restore" (`quarantine.restore_file`) go through ActionUI, and "Delete forever" (`quarantine.purge`) uses the destructive confirm.
4. Store use is shown against the quarantine store limit.
5. History lists `audit.query` records for `response.*` and `quarantine.*` with actor, result and whether undo is possible.
6. A "Take action" menu opens ActionUI forms for `response.block_ip`, `response.block_domain`, `response.stop_process`, `response.kill_process`, `response.lock_user`, `response.remove_file` and `response.restart_service`, showing the tool's refusal reasons when it refuses (e.g. "I won't block your own DNS server").

## Plain-language layer
- "Isolate <program>? It will be paused and cut off from the network. Nothing is deleted. You can release it later."
- "I won't block your own DNS server — that would cut you off from the internet."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `response.list_blocks` | blocks |
| `response.unblock_ip` | via ActionUI |
| `response.unlock_user` | via ActionUI |
| `response.block_ip / block_domain / stop_process / kill_process / lock_user / remove_file / restart_service` | manual actions via ActionUI |
| `quarantine.list` | vault |
| `quarantine.release_process` | via ActionUI |
| `quarantine.restore_file` | via ActionUI |
| `quarantine.purge` | via ActionUI (destructive) |
| `audit.query` | history and locked accounts |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | every change |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show blocks and quarantine` | nav |
| `Block an address` | response.block_ip |
| `Restart a service` | response.restart_service |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Tabs`, `ConfirmDialog`, `Button`
- States to design: nothing blocked, blocks, quarantine, history, refused
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
