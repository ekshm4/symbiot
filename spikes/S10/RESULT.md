# S10 — Can we ship one-command installs?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S10 · **Decision touched:** —
**Spec under test:** `03-agent/13-cli-and-packaging/install-and-service` behaviors 1–5
**Pass mark:** clean install → protected in < 2 min with no prompts beyond sudo; clean uninstall
**Run:** 2026-10-03, 02:00–02:15 · **Time box:** 3 days · **Used:** about 40 minutes

## 1. Answer

**PASS for the Agent on Debian, Ubuntu and Fedora.** One command installs a real
eBPF agent, the machine is protected in 9–52 seconds, nothing prompts, and removal
leaves nothing behind on any of the three.

**Not covered:** the Arch `PKGBUILD`, the user-level `symbiot-mediad` unit, upgrade
paths, and the Tauri App package (`.deb`/AppImage) — the row names the App too. The
Agent half is answered; the App half is not started.

Five spec points came out of it (§4), one of which is a bug waiting to happen:
`symbiot status` cannot read its own state directory as a normal user.

## 2. Numbers

A real `symbiotd` was packaged — it runs the preflight, attaches the S1 probes,
notifies systemd, writes a `protected` marker and logs events. "Protected" below means
that marker exists, i.e. the probes are actually attached and capturing.

| Target | Kernel | Package | One command | Install → protected | Service | Prompts | Leftovers |
|---|---|---|---|---|---|---|---|
| Debian 12 | 6.1.0-53 | `.deb` 473 KB | `apt-get install -y ./symbiotd_0.0.1-1_amd64.deb` | **8.9 s** (re-check 8.6 s) | active | **none** | **none** |
| Ubuntu 22.04.5 | 5.15.0-194 | same `.deb` | same | **12.9 s** | active | **none** | **none** |
| Fedora 44 | 6.19.10 | `.rpm` 520 KB | `dnf install -y ./symbiotd-0.0.1-1.x86_64.rpm` | **51.5 s** | active | **none** | **none** |

Budget is 120 s, so the worst case used 43% of it. Every install ran with **stdin
closed**, so a prompt would have failed the run outright, and the install logs contain
no prompt text.

**Clean uninstall**, checked item by item (`logs/*-leftovers.txt`): after
`apt-get purge` / `dnf remove`, all 8 of 8 paths are gone (`/usr/sbin/symbiotd`,
`/usr/bin/symbiot`, the unit file, `/etc/symbiot`, `/var/lib/symbiot`, `/run/symbiot`),
the `symbiot` group is gone, systemd no longer knows the unit, and no unit is failed.

**Behavior 1 (setup), verified on all three:** group `symbiot` created and the
installing sudo user added to it (`symbiot:x:109:spike`); `/etc/symbiot` created;
`/var/lib/symbiot` at `0700 root`; `/run/symbiot` at `0750 root:symbiot`; unit enabled
and started.

**Behavior 3 (hardening), verified at runtime:** the daemon's effective capability set
is `0x000000c00128102d` on all three guests, which decodes to exactly the ten
capabilities in `03-agent/01-runtime/process-and-privileges` behavior 3 — `cap_chown,
cap_dac_read_search, cap_fowner, cap_kill, cap_net_admin, cap_sys_ptrace, cap_sys_admin,
cap_sys_resource, cap_perfmon, cap_bpf` — with nothing extra and nothing missing. The
probes attach inside that set in 32 ms, and events flow within 5 s (60, 242 and 100
events logged on Debian, Ubuntu and Fedora).

**Behavior 2 (preflight), 5 of 5 cases** (`./test-preflight.sh`, output in
`logs/preflight-tests.txt`): kernel too old, BTF missing, no cgroup v2, all three at
once, and the supported case. Each failure prints the plain requirement and
"Nothing was installed or started." and exits 1 **before** anything is unpacked.

## 3. What surprised me

1. **A static musl binary makes the dependency story disappear.** `cargo-deb`'s `$auto`
   dependency scan found nothing to depend on, so the package declares only `systemd`.
   The *same* 1.6 MB binary ran unchanged on glibc Debian, glibc Ubuntu and Fedora 44.
   That is why one build covered three distros, and it is worth keeping deliberately.
2. **`symbiot status` cannot read its own state as a normal user** — and I hit it the
   hard way. My first harness timed "install → protected" by polling for the marker as
   the login user; `/var/lib/symbiot` is `0700 root` by behavior 1, so the poll could
   never succeed and the run reported 120 s (the timeout) instead of 8.9 s. The same
   wall makes `symbiot doctor` print `FAIL protected marker` for any non-root user. It
   is a real defect in the design, not just in my test (§4.3).
3. **The preflight cannot be the binary.** Behavior 2 reads as though the installer runs
   the agent's own preflight, but at `preinst`/`%pre` time the binary is not on disk
   yet. It has to be a shell check inside the packaging scripts — which also means that
   check is now duplicated in two languages and can drift.
4. **`rpm` has no concept of purge.** Behavior 4 says data is deleted "only on purge",
   which is a dpkg distinction. On rpm there is only erase, so the spike had to pick:
   it deletes data on erase. That is a decision the spec currently does not make.
5. **systemd rates the specified unit 7.9 EXPOSED.** The six directives behavior 3 names
   are real but partial; `systemd-analyze security` flags 25 more (`logs/debian12-hardening-post-install.txt`).
   For a product whose promise is "See everything. Share nothing.", shipping a unit that
   systemd calls EXPOSED is an avoidable look (§4.4).
6. **Fedora's 51.5 s is mostly `dnf`, not Symbiot.** Most of it is repository metadata
   refresh on a cold cache. The run did not isolate it, so treat 51.5 s as the honest
   end-to-end number on a fresh machine and not as the agent's own cost.

## 4. Scope consequence

All in `03-agent/13-cli-and-packaging/install-and-service` unless noted.

1. **Behavior 2 — say where the preflight lives.** "The installer runs the kernel
   preflight" should be "the packaging scripts run the preflight in `preinst`/`%pre`,
   before any file is unpacked", and should note that `symbiotd --preflight` carries the
   same check for `symbiot doctor`. Add a test for the abort path; it is the only part of
   behavior 2 that matters and the easiest to leave untested.
2. **Behavior 4 — define removal for rpm and Arch.** dpkg's remove/purge split does not
   exist there. Either state "erase deletes data on rpm and Arch, and that asymmetry is
   accepted", or keep data and document how a user deletes it.
3. **`symbiot status` and `doctor` must not read `/var/lib/symbiot`.** The `symbiot`
   group exists precisely so a normal user can reach the socket
   (`/run/symbiot/symbiotd.sock`, `0660 root:symbiot`). Status should ask the daemon over
   that socket. Relaxing the state directory to `0750 root:symbiot` would also work but
   exposes captured event data to every group member, which is the wrong trade for P1/P6.
   **Recommend the socket.** This is the one finding here that would otherwise ship as a
   bug: every non-root `symbiot status` would say the machine is not protected while it is.
4. **Behavior 3 — either harden further or say why not.** Free with no loss of function
   for what the Agent does (score 7.9 → ~5): `RestrictNamespaces=yes`,
   `LockPersonality=yes`, `MemoryDenyWriteExecute=yes`, `SystemCallArchitectures=native`,
   `RestrictSUIDSGID=yes`, `ProtectHostname=yes`, `ProtectClock=yes`, `UMask=0077`.
   Needs a decision because planned modules may want them: `ProtectKernelTunables`
   (nftables and sysctl writes), `ProtectControlGroups` (cgroup v2 socket matching for
   per-program blocking, S4), `ProtectKernelLogs` (the `log-stream` module), and
   `PrivateDevices`. The ones that cannot change are inherent: it runs as root with
   `CAP_BPF`, `CAP_SYS_ADMIN`, `CAP_KILL` and `CAP_CHOWN` on purpose.
5. **D-015 claims Arch; nothing here tests it.** Same gap S1 recorded. The `PKGBUILD` in
   the target layout is unwritten.

**Not a spec change, the honest limits of this spike:**

- The packaged daemon is a stub: probes, marker, event log, sd_notify watchdog. No
  pipeline, no SQLCipher, no socket, no tool API. A real `symbiotd` is bigger and slower
  to start, so 8.9 s is a floor, not a prediction.
- Only fresh installs were tested. Upgrades (`dpkg` conffile prompts on a changed
  `/etc/symbiot/symbiotd.toml` are a classic source of the prompt the pass mark forbids)
  are **untested** and are the most likely way to fail this mark later.
- The App package, the `symbiot-mediad` user unit, and `PKGBUILD` are not started.
- SELinux on Fedora was not exercised beyond a default Cloud image install; no custom
  policy was needed, which is itself mildly surprising for a BPF-loading daemon.

## 5. What it would take to turn a fail into a pass

It passed. If a future run fails the mark, in the order worth checking:

1. **An upgrade prompt**, not an install prompt — see the untested gap above. Fix by
   shipping config as a template plus a drop-in directory so the conffile never changes.
2. **`dnf` metadata time** on a slow link pushing past 120 s. Fix by measuring the
   install itself and documenting the metadata refresh as a prerequisite, or by shipping
   a repo so `dnf` has the package locally.
3. **A real daemon's start time** once storage and the pipeline exist. The marker should
   be written as soon as the probes attach, before storage opens, so "protected" stays
   early and honest.
4. **Preflight on an unsupported box**: already exercised, aborts cleanly before unpack.

## How to reproduce

```
cd spikes/S10 && ./build.sh                 # eBPF object, musl binaries, .deb and .rpm
./test-preflight.sh                         # behavior 2, including the abort path
sudo dpkg -i out/symbiotd_0.0.1-1_amd64.deb # or let the VM harness do it on a clean guest
```

Needs `cargo-deb` and `cargo-generate-rpm` (`cargo install --root ~/.local`), plus the S1
toolchain (nightly, `rust-src`, prebuilt `bpf-linker`). The guest harness is in the
session scratchpad: a fresh qcow2 overlay per run, a `xorriso` NoCloud seed, install with
stdin closed, then purge and an item-by-item leftover check.

**Ek reviews this before the results log in `10-discovery/FEASIBILITY-SPIKES.md` §3 is
filled in — that is a separate docs PR.** Spike code is never merged into product code.
