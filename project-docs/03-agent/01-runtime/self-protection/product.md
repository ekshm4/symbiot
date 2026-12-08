# Product Spec: Self-Protection

**Section:** 03-agent/01-runtime · **Spec:** self-protection
**Contracts:** agent-internal-interfaces@1.0.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Detect and report attempts to tamper with Symbiot itself: stopping it, editing its files, attaching debuggers or removing its probes.

## Problem
Malware that gains root often tries to blind security tools first. Root can't be fully prevented from doing anything, but tampering must never be silent.

## Goals
- Detect tampering with binary, config, keys, unit file
- Detect ptrace/attach on symbiotd
- Detect eBPF program detach
- Detect service stop by non-Symbiot actors
- Self-audit events

## Non-goals
- Preventing root from stopping the Agent (impossible without kernel lockdown)
- Protecting the App process (App is user-level)

## Behavior
1. Any write, rename, chmod or delete on `/usr/bin/symbiotd`, `/etc/symbiot/**`, `/var/lib/symbiot/keys/**` or the unit file emits a `configuration/change` event tagged `self_tamper` with the acting process.
2. A `ptrace` attach or `process_vm_readv` targeting the symbiotd PID emits a `syscall/admin` event tagged `self_tamper`.
3. Every 30 s the Agent verifies its eBPF programs are still attached; a missing program is re-attached and a `self_tamper` event is emitted.
4. A stop not initiated through `symbiot` CLI or systemd shutdown is recorded on next start as `agent/start` with `symbiot.tags: ["unclean_stop"]`.
5. Built-in rule `SYM-SELF-0001` turns any `self_tamper` event into an `ACT NOW` alert.
6. Reads of Symbiot's own config by other processes emit `file/access` tagged `self_audit` (prototype: "self-audit: /config read").

## Plain-language layer
- Alert: "Something tried to change or stop Symbiot itself. This is a common first step for attackers. Check what did it."
- Event line: "self-audit: /config read by <program>"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `configuration/change` | self files changed |
| `syscall/admin` | debug attach on symbiotd |
| `file/access` | own config read |

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Detection only; relies on capture-core event streams via subscription, not its own probes (except the attach check).

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
