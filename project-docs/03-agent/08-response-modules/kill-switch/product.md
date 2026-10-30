# Product Spec: Kill Switch (panic mode)

**Section:** 03-agent/08-response-modules · **Spec:** kill-switch
**Contracts:** module-interface@1.1.0, tool-schema@1.0.0, action-schema@1.0.0, operator-permissions@1.2.0
**Decisions:** D-016, D-024 (Proposed)

## Summary
One action that cuts all outgoing internet traffic except an allowlist (your remote control connection, DNS resolver, SSH) — and one action to restore it.

## Problem
When data may be leaving right now, reviewing alerts is too slow; users need an immediate, reversible brake.

## Goals
- Engage < 500 ms
- Allowlist keeps control channel
- Survives Agent restart and reboot
- Visible everywhere
- Operator auto-trigger only if enabled (D-016)

## Non-goals
- Per-app network control (Response/Quarantine)
- Blocking inbound (only egress is cut; inbound SSH stays)

## Behavior
1. `kill_switch.engage {reason}` installs table `inet symbiot_killswitch` dropping all egress except: loopback, established connections to paired App addresses, the configured DNS resolver(s), and inbound-SSH replies; default allowlist from `kill_switch.allowlist`.
2. Engage completes in < 500 ms and emits `network/denied` summary events every 10 s with dropped-connection counts per process.
3. `kill_switch.release` removes the table and records duration.
4. The engaged state is persisted; after Agent restart or reboot, the Agent re-applies it before starting modules.
5. `system.status` includes `kill_switch: {engaged, since, reason, by}` so every client can show the banner.
6. When `kill_switch.operator_auto_trigger = true`, the executor may run engage for actor `operator` without confirmation only while an open ACT NOW alert of category `exfiltration` or `c2` exists; otherwise engage is gated like any write.
7. `kill_switch.engage` with `timeout` auto-releases after the timeout.
8. Dry run returns the exact allowlist and the count of current connections that would be cut.

## Plain-language layer
- Button: "Cut off the internet"
- Banner: "Kill Switch on — internet is cut except the allowlist. [Turn off]"
- Confirm: "Cut off the internet? Everything except your Symbiot connection, DNS and SSH will be blocked. You can turn it off with one click."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `kill_switch.engage` | write | yes | human, remote_human, operator |
| `kill_switch.release` | write | yes | human, remote_human |
| `kill_switch.status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `kill_switch.set_allowlist` | write | yes | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `network/denied` | periodic drop summaries |
| `agent/change` | engaged/released |

## Config
Under `[kill_switch]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `allowlist` | string[] | `[loopback, paired_apps, dns_resolver, ssh_inbound]` | extra entries: CIDRs, host:port |
| `operator_auto_trigger` | bool | `false` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Release is human-only so an AI can't undo a human's panic action. Paired App addresses come from the pairing store, never from event content.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
