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

## Writes: what lands, and what only gets recorded

The plan lifecycle is served (`actions.plan`, `actions.confirm`,
`actions.get`, `actions.list`, `actions.cancel`, `actions.retry_step`,
`actions.skip_step`, `audit.query`), and `tools/dev/check_tools.py` passes:
every tool the App calls in production is served. Two of those writes do not
change the machine, and the difference matters:

- **`response.block_ip` does NOT apply the block.** It computes the `nft`
  change set, records it, and returns `applied: false` with the reason —
  running the rule needs privilege the daemon does not have in this build,
  and there is no privileged helper yet. The App shows this as a warning, not
  as "Done". A security tool reporting a block that did not happen is the one
  answer a user cannot check for themselves, so it says which it was
  (`writeapi.rs: a_block_reports_that_it_was_not_applied`, and the same over
  the socket).
- **`response.unblock_ip`** has the same limit, for the same reason.
- **`destinations.set_verdict` and `pairing.revoke_client` are real.** The
  verdict lands in the cache with the previous value as its undo and the
  person's name in the destination's history; the revocation removes the
  client immediately and writes a pairing audit record. Neither needs
  privilege.
- **Nothing runs without its gate.** Under the default profile
  (`routine-maintenance`) every write waits for a human, submitting a plan
  runs nothing, and the Agent refuses a confirmation from any actor that is
  not `human` or `remote_human` — including the dev bridge, which connects as
  `operator:dev-bridge` precisely so it cannot stand in for consent.
- **`actions.pause` and `actions.resume` are not implemented.** They are in
  `tool-api.md` §1; the App's client throws a named error rather than
  returning the plan unchanged, which would look like a pause that silently
  did not happen.
- **No live plan updates.** There is no `actions.subscribe`, so the App learns
  a plan's new state from the reply to its own confirm. One App sees its own
  work; a second App watching the same plan does not update until it asks.

## Not yet built

- **Pausing capture is denied by the default profile.** `capture.pause` and
  `capture.resume` are served and real — they move the one flag the reporter
  and the queue share — but their category is `capture_change`, which
  `routine-maintenance` denies. That is deliberate: nothing stops the
  watching unless the user switches to `full-control` on purpose. The status
  bar shows the refusal and names the category, so it is clear what to
  change.
- **`lookups.update` is not registered.** Atomic list replacement works and
  is tested; exposing it needs increment 2's list management.
- **Pairing cannot happen: there is no listener.** The parts around it are
  built now — `certs.rs` generates the Agent's ECDSA P-256 certificate with
  `rcgen` (0600 key, 0700 directory, ten years), `cert_generation_available()`
  returns true, and paired clients persist in the encrypted store's `pairing`
  namespace, so a restart no longer unpairs every device. What does not exist
  is the TCP/mTLS listener, `pairing.exchange`, the `symbiot pair` CLI and
  role enforcement on the wire. So no client can pair, and
  `pairing.list_clients` returns an empty list and says so, because an empty
  list otherwise reads as "nothing is paired".
- **The process tree's CPU figure is a lifetime average**, not an
  instantaneous sample — `(utime+stime)/(uptime-starttime)`, which is what
  `ps`'s `%CPU` column reports. One read of `/proc` cannot produce a live
  sample, and the answer carries `cpu_basis: "lifetime_average"` so the
  number is not mistaken for "right now".
- **No ML detection.** Alerts come from rules only (`detector.type: "rule"`).
  The anomaly model is a later increment, so `ml.score` is never present and
  the Services Tree's own malware flag is never set — a guessed flag would
  teach the user to distrust the real one the first time it appeared.
- **Three rules ship**, and that is a floor rather than a set: the ones that
  would be most useful need data this build does not capture. See the comment
  at the top of `agent/symbiotd/rules/default.yaml` for which and why. What
  does ship fires on real activity: a program run from /tmp, a program run
  from a hidden folder outside $HOME, and a port opened to the network.
- **Alerts and the audit chain both persist.** Both are written to the
  encrypted store, so the inbox, every triage decision and the hash-chained
  record of who made it survive a restart. The chain is VERIFIED on load and
  the Agent says so either way: "chain verifies", or a warning naming how
  many records checked out, where the break is and which half failed. A log
  that no longer verifies is the one thing it must not keep quiet about.
- **Retention does not prune either yet.** Events have a retention pass;
  alerts and audit records grow until the disk does. The audit log is
  append-only by design (`tool-api.md` §1: "read-only; no delete/edit method
  exists") and pruning it needs the segment markers `audit.rs` already
  supports but nothing calls.
- **The inbox polls.** There is no `alerts.subscribe`, so the App asks
  `alerts.query` every few seconds. An ACT NOW alert can be one interval old
  before its desktop notification fires.

## The coding agent

Built at the user's direction outside any increment (RETURN-QUEUE group 4),
so it is newer and less exercised than the rest.

- **The loop has never driven a real model end to end.** Every part is tested
  against a fake one — the JSON protocol, the refusals, the gating, the apply
  and the undo — but no local model has actually run a task here, because this
  build machine has no model runtime installed. The most likely failure is a
  small model not holding the one-JSON-object-per-turn protocol; the loop
  survives that by design (an unparseable reply is a turn that did nothing and
  asked again) but how often it happens is unmeasured.
- **The sandbox needs the shipped AppArmor profile, the package installs it,
  and this is now verified end to end.** On Ubuntu 24.04 the acceptance run
  shows the profile installed, loaded into the kernel, granting a namespace
  and no file rule, and an unprivileged user creating a sandbox through it
  (21 checks, 0 failures, kernel 6.8.0). A `cargo`-built or tarball install
  does not install the profile, so that path still needs the two commands by
  hand.
- **The sandbox's runtime tests skip rather than pass when it is blocked.**
  Nine of them assert what a sandboxed process actually cannot reach — the
  control socket, `~/.ssh`, a `.env`. On a machine where no sandbox can be
  built they print SKIPPED with the reason. They have not run on this box.
  **This hid a real bug for as long as it existed:** `usable()`'s probe left
  /lib64 out of its binds, so it failed with a missing ELF interpreter and
  reported BLOCKED on machines where the sandbox worked — indistinguishable
  from this box's genuine AppArmor restriction, and nothing went red because
  the tests skip either way. Fixed by building the probe from the same
  SYSTEM_RO list as the policy. The lesson stands for the nine: a skipped
  test is not a passing one, and here it was concealing the failure.
- **`run_command` takes no shell.** A line with `|`, `&&`, `;`, `>` or `$()`
  is refused rather than run, so a task that genuinely needs a pipeline has to
  be done by the person in the terminal. This is a deliberate trade: the
  alternative is an agent that can write any shell line it likes.
- **Permission modes are session state, not settings.** They reset to "ask
  every time" on every launch. That is the safe default and it is also not yet
  the persisted preference the spec describes.
- **Saved commands and notebooks (D-050) are not built.**
- **The Agent SDK provider is not built.** It needs Node and the closed
  `@anthropic-ai/claude-code` binary, so it can never be the default in a
  local-first app; it is a selectable backend behind the same amber badge as
  any hosted model, and that work has not started.
- **What the modes cannot do is enforced twice, deliberately.** Symbiot's own
  controls — block an address, change a profile, pause capture — always go
  through plan → confirm, whatever the App is set to. The App refuses first
  (`permissions.ts`) and the Agent refuses anyway (`plan.rs` maxes the gate
  over profile, effect and actor; `coding_agent` maps to Confirm; `shell_exec`
  is not in `AUTO_ALLOWED`; only a human may confirm). The duplication is the
  point: the App's copy is a better message, the Agent's copy is the boundary.

## Enrichment and data

- **Network capture is a `/proc` poller, not a kernel probe.** `ebpf-network`
  wants probes on connect/accept/close. This build polls `/proc/net/{tcp,udp}`,
  which has two honest limits: a connection that opens and closes between two
  polls is never seen, and process attribution needs `/proc/<pid>/fd`, which a
  non-root user can only read for its own processes. Every event it emits
  carries `symbiot.capture_method: "proc_poll"` so nothing downstream mistakes
  it for probe data, and unattributed flows are counted rather than hidden.
  Byte counts and durations are absent, not zero.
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
- **The packaging acceptance suite has now completed an install.** On Ubuntu
  24.04 (the spec's image) it passes 21 checks with 0 failures: apt install,
  group and directory modes, the unit enabled and active with READY=1
  arriving, the socket 0660 root:symbiot, group-member and non-member status
  paths, `doctor`, 93 live process events in 25 s over real eBPF, the
  AppArmor profile, and a purge that leaves nothing. On Debian 12 it
  correctly REFUSES — glibc 2.36 against `Depends: libc6 (>= 2.39)` — and
  skips the rest rather than testing binaries that cannot run. **Ubuntu 22.04
  (glibc 2.35) is refused for the same reason**, so 24.04 is currently the
  only distribution the package can install on.
- **The flood fixture has not run.** 50k events/s against a real kernel needs
  the VM.
- **`rpm` and `appimage` have never been built.** Both are in
  `bundle.targets`; only the `deb` path has been built or tested, and S10
  noted rpm has no purge, so uninstall needs an answer of its own there.

## Scope

- **One machine.** Multi-agent aggregation is planned and not built.
- **Remote operator is off and unbuilt.** Every remote capability is behind a
  flag that is false and has no implementation behind it yet.
- **AI is optional and does nothing on its own.** It proposes; a human
  confirms. With no model configured every other feature works unchanged.

## Blocked on this build machine specifically

Not design limits — things this particular box cannot do, listed so they are
not mistaken for missing work:

- **No `tokio-rustls` offline.** `rustls` 0.23 and `rcgen` 0.13 ARE in the
  registry, so certificate generation is built and tested; the async TLS
  wrapper the listener needs is not, which is why the remote server (TLS 1.3,
  pinned client certificates) is still unbuilt. The pairing logic around it —
  codes, lockout, the stored fingerprint, revocation — is built and tested.
- **No MaxMind reader and no `.mmdb`.** `geoip_local`'s absent-database half is
  tested for real; the parse half is not.
- **No Playwright.** Its core is not in the npm cache and its browsers need
  network, so every `e2e` and `visual` test is recorded as skipped with that
  reason rather than quietly passing at a weaker level.
- **No signing key, no flatpak-builder, no aarch64 toolchain.**
- **No root and no VM**, so the packaging install/uninstall matrix, the flood
  fixture and the capability-drop check cannot run here.
