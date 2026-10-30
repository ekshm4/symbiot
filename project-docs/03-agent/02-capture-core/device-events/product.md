# Product Spec: Device Events

**Section:** 03-agent/02-capture-core · **Spec:** device-events
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Report devices being plugged in or removed (USB, network cards, disks) and programs opening the camera or microphone devices.

## Problem
USB attacks, surprise cameras and silent microphone use are high-signal events; the prototype logs every camera open.

## Goals
- USB add/remove with vendor, product, serial, class
- NIC state changes incl. promiscuous flag
- Opens of /dev/video* and /dev/snd/* with process
- Block device add/remove

## Non-goals
- Allowing/blocking devices (USB Guard, 03-agent/08)
- PipeWire-level microphone attribution (media helper, 03-agent/10)

## Behavior
1. Plugging a USB device produces `device/connection` with vendor_id, product_id, serial, name and interface classes (e.g. `hid`, `storage`) within 500 ms.
2. Removing it produces `device/end` with the same identifiers.
3. A process opening `/dev/videoN` produces `device/access` with `device.type: camera`, the path and the accessing process (prototype: "camera opened /dev/video10").
4. A process opening a `/dev/snd/pcmC*c` capture device produces `device/access` with `device.type: microphone`.
5. A network interface entering promiscuous mode produces `device/change`-style event `device/access` with `device.type: nic` and tag `promiscuous_on`; leaving it emits tag `promiscuous_off`.
6. At startup, currently connected USB devices are emitted once as `event.kind: state` so USB Guard can learn the baseline.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `device/connection` | plug in |
| `device/end` | unplug |
| `device/access` | camera/mic/NIC events |

## Config
Under `[capture.device_events]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.device.enabled` | bool | `true` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
