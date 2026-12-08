# Product Spec: USB Guard

**Section:** 03-agent/08-response-modules · **Spec:** usb-guard
**Contracts:** module-interface@1.1.0, tool-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

## Summary
Decide which USB devices may connect: learn the devices you already use, hold new ones (especially fake keyboards) until you approve them, and log everything.

## Problem
A USB stick pretending to be a keyboard can type commands in seconds (BadUSB). Linux trusts every device by default.

## Goals
- Monitor mode (default) and Enforce mode
- Baseline learning
- Allow/deny lists by vendor:product:serial + interface classes
- Held devices await approval
- HID burst detection

## Non-goals
- Blocking non-USB buses (Thunderbolt authorization is separate, later)
- Device firmware inspection

## Behavior
1. On first enable, all currently connected devices are added to the allowlist (baseline) so the user's own keyboard is never blocked.
2. In `monitor` mode, a new device is allowed and emits `device/connection`; a new device exposing an HID keyboard interface raises WATCH.
3. In `enforce` mode, the module sets `authorized_default=0` on USB controllers; new non-allowlisted devices stay unauthorized and emit `device/denied` with a pending approval.
4. `usb_guard.allow_device {id, persist}` authorizes a held device (persist adds it to the allowlist); `usb_guard.deny_device` keeps it blocked and optionally persists a deny rule.
5. A device combining storage and HID interfaces, or an HID device typing > 30 keys/s within 2 s of connecting (measured from input event rate), raises ACT NOW tagged `badusb_suspect` and suggests `usb_guard.deny_device`.
6. If the Agent stops while in enforce mode, `authorized_default` is restored to 1 on clean shutdown so the machine is never left unable to add a keyboard.
7. Switching to `enforce` requires confirmation and shows the current allowlist count.

## Plain-language layer
- "A new USB device '<name>' was plugged in and is waiting for your OK. [Allow once] [Always allow] [Block]"
- "This USB device says it's a keyboard and started typing by itself. This is a known attack. [Block it]"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `usb_guard.list_devices` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `usb_guard.allow_device` | write | yes | human, remote_human |
| `usb_guard.deny_device` | write | yes | human, remote_human, operator |
| `usb_guard.set_mode` | write | yes | human, remote_human |
| `usb_guard.list_rules` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `device/connection` | allowed device |
| `device/denied` | held/blocked device |

## Config
Under `[modules.usb_guard]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `mode` | enum monitor|enforce | `monitor` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Allowing a device is human-only: an AI must never approve a keyboard.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
