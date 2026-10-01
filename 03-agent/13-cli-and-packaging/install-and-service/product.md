# Product Spec: Install and Service

**Section:** 03-agent/13-cli-and-packaging · **Spec:** install-and-service
**Contracts:** config-schema@1.0.0
**Decisions:** D-015 (Proposed), D-028 (Proposed), D-039 (Proposed)

## Summary
Package Symbiot for the supported distros, install it as a hardened systemd service with the `symbiot` group, and uninstall it cleanly.

## Problem
Non-coders must be able to install with one command, and removal must leave nothing (especially no firewall rules or certificates) behind.

## Goals
- .deb, .rpm, PKGBUILD
- systemd units (symbiotd + user symbiot-mediad)
- Group setup
- Preflight check
- Clean uninstall

## Non-goals
- App packaging (App batch)
- Auto-update service (later)

## Behavior
1. Installing creates group `symbiot`, adds the installing (sudo) user to it, creates `/etc/symbiot`, `/var/lib/symbiot` (0700), and enables + starts `symbiotd.service`.
2. The installer runs the kernel preflight first and aborts with the plain requirement message on unsupported systems.
3. `symbiotd.service` sets `CapabilityBoundingSet` to the runtime keep-set, `NoNewPrivileges=yes`, `ProtectHome=read-only`, `ProtectSystem=full` with writable `/var/lib/symbiot /run/symbiot /etc/symbiot`, `Restart=on-failure`, `WatchdogSec=30s`.
4. Uninstall (package removal with purge) stops the service, releases the kill switch, removes all `symbiot_*` nftables tables, removes the Symbiot CA from all trust stores recorded in the ledger, and deletes data only on purge.
5. `symbiot doctor` checks kernel, BTF, cgroup v2, nftables, fanotify, group membership, socket, and prints fixes.

## Plain-language layer
- "Symbiot is installed and protecting this machine. Open Symbiot App or run: symbiot status"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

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
