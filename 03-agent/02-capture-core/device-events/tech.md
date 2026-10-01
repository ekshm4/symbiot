# Tech Spec: Device Events

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
udev netlink (NETLINK_KOBJECT_UEVENT) via `udev` crate for USB/block; rtnetlink link-flag monitoring for promiscuous mode; device opens via the file capture's sensitive-read path on `/dev/video*` and `/dev/snd/*`.

## Target layout
- `crates/symbiot-capture/src/device/udev.rs` — uevent monitor, sysfs attribute reads
- `crates/symbiot-capture/src/device/nic.rs` — rtnetlink IFF_PROMISC watcher
- `crates/symbiot-capture/src/device/opens.rs` — registers /dev interests with file capture

## Proposed changes
### 1. udev monitor
Parse USB interface classes from sysfs `bInterfaceClass`.

### 2. NIC watcher
Diff flags per ifindex.

### 3. Device opens
Map dev paths to device types.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `usb_add_event` | integration-root |
| 2 | `usb_remove_event` | integration-root |
| 3 | `camera_open_event` | integration-root |
| 4 | `mic_device_open_event` | unit |
| 5 | `promisc_event` | integration-root |
| 6 | `usb_baseline_state` | unit |

## Rollout / migration
None — new code, no existing data or users.
