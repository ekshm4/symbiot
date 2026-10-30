# Product Spec: Packaging

**Section:** 99-integration · **Spec:** packaging
**Contracts:** agent-internal-interfaces@1.0.0, app-feature-interface@1.0.0, tool-api@1.1.0, app-agent-protocol@1.0.0, event-schema@1.0.0, alert-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

## Summary
Build and ship both products: the Agent as .deb/.rpm/PKGBUILD with hardened systemd units, and the App as AppImage/.deb/.rpm/Flatpak — installable and cleanly removable on every supported distro.

## Problem
Non-coders must install with one step and remove with nothing left behind (especially firewall rules and the TLS CA).

## Goals
- Agent packages (from 03-agent/13)
- App packages
- Signed artifacts
- Clean install/uninstall matrix
- Version alignment

## Non-goals
- App stores
- Auto-update (later)

## Behavior
1. CI builds Agent packages (via 03-agent/13's tooling) and App packages (AppImage, .deb, .rpm, Flatpak) for x86_64 and aarch64.
2. Installing the Agent then the App on each supported distro (Ubuntu 22.04/24.04, Debian 12, Fedora 40, Arch) reaches the working 'protecting this machine' state; documented in a matrix.
3. Uninstalling removes the service, releases the kill switch, removes all `symbiot_*` nftables tables and the Symbiot CA from every trust store, and (on purge) deletes data; a post-uninstall check finds no residue.
4. Agent and App versions are checked for protocol compatibility at connect; mismatches show the plain update message.
5. Release artifacts are checksummed and signed; the public key and verification steps are documented.
6. A single `just release <version>` (or make target) produces every artifact reproducibly.

## Plain-language layer
- None (no user-facing text).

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
