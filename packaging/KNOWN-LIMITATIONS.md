# Known limitations — first release

Written from what the build actually established, not from a wish list. Each
item says what does not work, and where the evidence is.

`99-integration/release-checklist` behaviour 6 requires this list to exist
and be published. `tools/dev/check_release.py` checks it is here and
non-empty; keeping it honest is a human job.

## Kernel and capture

- **Kernels below 5.15 are unsupported.** The Agent refuses to start on one
  and says so, rather than attaching probes that would silently see nothing
  (`runtime_behaviours.rs: an_old_kernel_or_missing_btf_is_refused_with_a_reason`).
- **QUIC is not inspected.** It is UDP, so a QUIC flow is captured as a UDP
  aggregate per 10 s window with no protocol detail. The destination, the
  process and the byte counts are right; what was requested is not visible.
- **No CO-RE.** `aya-ebpf` 0.1 cannot read kernel structs, so every probe
  reads tracepoint fields at offsets resolved at runtime from
  `/sys/kernel/tracing/events/*/format`. This works across kernel versions
  but means a tracepoint a distro has renamed is reported as missing rather
  than silently misread.
- **arm64 is untested.** No emulator was available on the build machine. The
  code is architecture-independent, but nothing has run there.
- **Loopback traffic is off by default.** On a developer machine it is most
  of the traffic; `capture.network.include_loopback` turns it on.

## Not yet built

- **Write and destructive tools are not served.** The Agent serves six read
  tools. The App already has UI for `destinations.set_verdict`,
  `response.block_ip` and `pairing.revoke_client`, and those three buttons
  cannot work until the plan lifecycle (PLAN → CONFIRM → EXECUTE) lands.
  `tools/dev/check_tools.py` names them and fails while they dangle.
- **`capture.pause` has no caller.** The pause state is correct and shared
  between the reporter and the queue, but no tool sets it yet, for the same
  reason: it is a write.
- **`lookups.update` is not registered.** Atomic list replacement works and
  is tested; exposing it needs the plan lifecycle.

## Enrichment and data

- **No GeoIP database ships.** With no `.mmdb` in `/var/lib/symbiot/geo/`,
  `destination.geo.*` and `destination.as.*` are absent and `system.status`
  reports `geo: unavailable`. Fields are left absent rather than blank, so
  nothing downstream reads a placeholder as a real location. The MaxMind
  reader itself is not written.
- **First-seen sets are hash sets, not bloom filters.** They persist across
  restarts and decay at 90 days. The spec names bloom filters for size; the
  practical bound is the number of distinct processes and destinations on one
  machine, which fits. A bloom false positive would mark a genuinely new
  thing as already-seen, which is the wrong way to be wrong.
- **Community ID is not the v1 algorithm.** Both directions of one flow
  produce the same id, which is what every consumer needs, but the value is
  not the seeded base64 digest an external tool would recognise.

## Testing and release

- **No end-to-end harness.** Nothing drives the built App against a running
  Agent. Playwright is not installable offline and its browsers need network,
  so the e2e and visual-regression tests in the tracker are recorded as
  skipped with that reason rather than quietly passing at a weaker level.
- **No CI benchmark gate.** The per-source performance budget is enforced in
  unit tests; the CI job that fails a build on regression does not exist.
- **The packaging acceptance suite needs a root install.** It has run on
  Debian 12 and Ubuntu 22.04 in a VM, not on this build machine.
- **The flood fixture has not run.** 50k events/s against a real kernel needs
  the VM.

## Scope

- **One machine.** Multi-agent aggregation is planned and not built.
- **Remote operator is off and unbuilt.** Every remote capability is behind a
  flag that is false and has no implementation behind it yet.
- **AI is optional and does nothing on its own.** It proposes; a human
  confirms. With no model configured every other feature works unchanged.

## Blocked on this build machine specifically

Not design limits — things this particular box cannot do, listed so they are
not mistaken for missing work:

- **No TLS crate offline.** No rustls, tokio-rustls, native-tls or rcgen is in
  the cargo registry here, so the remote server (TLS 1.3, pinned client
  certificates) is unbuilt and the Agent's own ECDSA P-256 certificate is not
  generated. The pairing logic around it — codes, lockout, the stored
  fingerprint, revocation — is built and tested.
- **No MaxMind reader and no `.mmdb`.** `geoip_local`'s absent-database half is
  tested for real; the parse half is not.
- **No Playwright.** Its core is not in the npm cache and its browsers need
  network, so every `e2e` and `visual` test is recorded as skipped with that
  reason rather than quietly passing at a weaker level.
- **No signing key, no flatpak-builder, no aarch64 toolchain.**
- **No root and no VM**, so the packaging install/uninstall matrix, the flood
  fixture and the capability-drop check cannot run here.
