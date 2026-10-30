# Section: 03-agent/08-response-modules

**Formerly:** `agent/08-response-modules` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Four modules that act when something is wrong — always through PLAN → CONFIRM → EXECUTE: Response (block IPs, stop programs, lock accounts), Quarantine (freeze and isolate programs and files), USB Guard (allow/deny USB devices) and Kill Switch (panic mode: cut the internet except an allowlist).

## Owns
- `crates/modules/response/`
- `crates/modules/quarantine/`
- `crates/modules/usb_guard/`
- `crates/modules/kill_switch/`
- `crates/symbiot-nft/ (shared nftables helper for symbiot_* tables)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-016, D-017, D-024, D-039 (all Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md`
- Network-namespace test harness (`tools/netns-harness/`) for nftables effects without touching the host
- Fixture `sysupd_exfil`, `usb_badusb`

## Specs in this section (build order)
1. `response/` — The basic toolbox for acting on threats: block or unblock an IP or domain, stop a program, lock or unlock a user account, move a file to safe-keeping, restart a service.
2. `quarantine/` — Isolate a suspicious program or file without destroying evidence: freeze the program, cut its network, lock the file away — and release it if it was a false alarm.
3. `usb-guard/` — Decide which USB devices may connect: learn the devices you already use, hold new ones (especially fake keyboards) until you approve them, and log everything.
4. `kill-switch/` — One action that cuts all outgoing internet traffic except an allowlist (your remote control connection, DNS resolver, SSH) — and one action to restore it.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `response.block_ip` | write | response |
| `response.unblock_ip` | write | response |
| `response.block_domain` | write | response |
| `response.list_blocks` | read | response |
| `response.stop_process` | write | response |
| `response.kill_process` | destructive | response |
| `response.lock_user` | write | response |
| `response.unlock_user` | write | response |
| `response.remove_file` | write | response |
| `response.restart_service` | write | response |
| `quarantine.isolate_process` | write | quarantine |
| `quarantine.release_process` | write | quarantine |
| `quarantine.quarantine_file` | write | quarantine |
| `quarantine.restore_file` | write | quarantine |
| `quarantine.list` | read | quarantine |
| `quarantine.purge` | destructive | quarantine |
| `usb_guard.list_devices` | read | usb-guard |
| `usb_guard.allow_device` | write | usb-guard |
| `usb_guard.deny_device` | write | usb-guard |
| `usb_guard.set_mode` | write | usb-guard |
| `usb_guard.list_rules` | read | usb-guard |
| `kill_switch.engage` | write | kill-switch |
| `kill_switch.release` | write | kill-switch |
| `kill_switch.status` | read | kill-switch |
| `kill_switch.set_allowlist` | write | kill-switch |

## Section budget
Every tool completes in < 2 s (kill switch engage < 500 ms); idle cost ~0.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Every write tool supports dry run and returns an undo where reversible
- [ ] Tests run inside network namespaces / throwaway VMs, never against the developer host firewall
- [ ] Uninstall/disable removes all `symbiot_*` nftables tables (verified)

## Do not touch
- Executor gating (tools assume they're called by the executor only)
- Firewall rules not in `symbiot_*` tables

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
