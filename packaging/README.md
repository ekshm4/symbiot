# `packaging/`

`03-agent/13-cli-and-packaging/install-and-service`, behaviours 1, 2, 3 and 5.

```sh
cargo build --release --manifest-path agent/symbiotd/Cargo.toml
./packaging/build-deb.sh            # needs NO root; only installing does
python3 packaging/test-packaging.py # 47 checks
```

| File | |
|---|---|
| `systemd/symbiotd.service` | behaviour 3, plus the eight directives D-072 proposes |
| `preflight/preflight.sh` | behaviour 2's kernel check, shipped for `symbiot doctor` |
| `debian/preinst` | behaviour 2 **inlined**, because the package is not unpacked yet |
| `debian/postinst` | behaviour 1: group, the installing user, directories, enable + start |
| `debian/postrm` | purge removes the store and the config |
| `apparmor/symbiot-bwrap` | lets `bwrap` create a user namespace — see below |
| `build-deb.sh` | builds the `.deb` and refuses to ship fixtures (D-057) |

## Two packages, and the App is the second one

`build-deb.sh` builds the **Agent** — `symbiotd`, the `symbiot` CLI, the unit,
the preflight script and the tool registry. It does not build the cockpit.
The cockpit is a Tauri app and is bundled by Tauri:

```sh
cd app
CARGO_NET_OFFLINE=true npx tauri build --bundles deb
# -> app/src-tauri/target/release/bundle/deb/Symbiot App_0.1.0_amd64.deb
```

| | Package | Ships |
|---|---|---|
| Agent | `symbiot` | `/usr/bin/symbiotd`, `/usr/bin/symbiot`, the unit, the AppArmor profile |
| App | `symbiot-app` | `/usr/bin/symbiot-app`, the desktop entry, the icons |

Install the Agent first; the App declares `Depends: symbiot, bubblewrap`, so
`apt` will do that for you from a local file install too.

**The package name is derived from `productName`, not from `mainBinaryName`.**
That is worth knowing because `productName: "Symbiot"` produced
`Package: symbiot` — the Agent's own package name — so installing the App
would have replaced the Agent, and once `Depends` was added it declared a
dependency on itself. `productName` is now `"Symbiot App"` and
`mainBinaryName` keeps the executable `symbiot-app` rather than a path with a
space in it. `test-packaging.py` asserts the two names differ whenever an App
bundle is present.

`rpm` and `appimage` are in `bundle.targets` and have not been built or
tested; only the `deb` path has.

## The AppArmor profile is not optional on Ubuntu 24.04

Ubuntu 24.04 and later ship `kernel.apparmor_restrict_unprivileged_userns=1`
as the **default**, and `bwrap` carries no AppArmor profile. So on a current
Ubuntu, with nothing else wrong, the coding agent's sandbox cannot be created
and every command it would run is refused.

The `.deb` ships `apparmor/symbiot-bwrap` to `/etc/apparmor.d/` and `postinst`
loads it with `apparmor_parser -r`. A failure to load does not fail the
install — a machine without AppArmor does not need it, and the Agent works
fine without the coding agent — and the App then shows the reason and the fix
in its own words, with "run on host" available per command.

It ships in the **Agent's** package even though only the App's coding agent
uses the sandbox. That is on purpose: the Agent's package is the one with root
install hooks, so its `postinst` can run `apparmor_parser`. Tauri can attach a
`postInstallScript` to the App's `.deb`, so the profile could move there and
arguably belongs there — a headless Agent install needs no sandbox. It has not
moved because the current arrangement is the one the acceptance suite tests.

The profile grants `userns,` and **no file rule**. A test asserts that: the
moment it grants file access, the sandbox's own rules stop being what decides
what a command can see. Installing from a tarball or a `cargo` build does not
install it, so that path needs:

```sh
sudo install -m644 packaging/apparmor/symbiot-bwrap /etc/apparmor.d/
sudo apparmor_parser -r /etc/apparmor.d/symbiot-bwrap
```

## Three traps worth knowing

**`@bpf` is not a systemd syscall group.** `SystemCallFilter=@system-service @bpf`
is the obvious spelling and it is wrong: systemd logs *"Unknown system call
group, ignoring"* and proceeds with `@system-service` alone, which contains
neither `bpf` nor `perf_event_open` (both are `@privileged`). The unit would
load, start, and then block every eBPF program load — capture silently dead,
with the hardening that caused it looking correct. `systemd-analyze verify`
found it; a test now asserts the group is absent and both syscalls are named.

**Two hardening directives must stay off, and are listed rather than omitted so
nobody adds them later.** `MemoryDenyWriteExecute` would stop eBPF loading.
`ProtectControlGroups` would break per-program blocking, which S4 measured
working through `socket cgroupv2` and which D-075 specifies.

**The preflight cannot call the thing it gates.** In `preinst` the package is
not unpacked, so `/usr/bin/symbiotd` does not exist — S10 found this. The check
is inlined shell, and a test asserts `preinst` references neither the binary nor
the shipped script.

## What is not done

Behaviour 4's full teardown (kill switch, `symbiot_*` nftables tables, the CA
trust-store ledger) has nothing to undo yet, because increment 0 creates none of
those; `postrm` says so rather than implying the system is clean. No rpm or
Arch packaging — S10 noted rpm has no purge, so behaviour 4 needs an rpm answer
of its own. **The package has never been installed**: that needs root, and a
clean-VM install is increment 0's acceptance test.

## The acceptance test

```sh
./packaging/build-deb.sh
GUEST_DEADLINE=1800 ./packaging/run-acceptance.sh \
    packaging/acceptance/inc0.sh debian-12 2048 \
    "dist/symbiot_0.1.0_amd64.deb:/root/symbiot.deb"
```

`run-acceptance.sh` needs **no host root**: a qcow2 overlay per run, a NoCloud
seed built with `xorriso`, QEMU user-mode networking, serial console for output.
Inside the guest we *are* root, which is what makes this runnable where `sudo`
is not available. It is derived from `spikes/S4/run-guest.sh` and **committed**,
because S1 and S10 lost theirs to a session scratchpad and could not afterwards
be reproduced as their write-ups described.

### It does not pass yet, and the reason is the point

The binaries need **glibc 2.38**, and every cached image is older — Debian 12
has 2.36, Ubuntu 22.04 has 2.35 — so the main clause of increment 0's "Done
when" (*install, then see live process starts*) has not run.

It was 2.39, and one of the two causes was avoidable:

| Symbol | From | Status |
|---|---|---|
| `pidfd_spawnp`, `pidfd_getpid` (2.39) | `std::process::Command`, used once to shell out to `id -nG` in `symbiot doctor` | **fixed** — reads `/proc/self/status` and `getgrnam` instead, dropping that binary to **2.34** |
| `__isoc23_strtol` (2.38) | SQLCipher's C, compiled against glibc 2.38+ headers, which redirect `strtol` for C2x | **not fixed** |

The second resisted `-std=gnu11` and `-D__GLIBC_USE_C2X_STRTOL=0`: `features.h`
defines that macro itself from `_GNU_SOURCE`, so a command-line define is
overridden. **The right fix is a build container on the oldest supported
distribution**, which is what a release pipeline does — not fighting the
headers. Noted rather than pursued.

The first one is worth the attention anyway: a single `std::process::Command`,
used to ask a question the kernel had already answered, raised the whole
package's glibc floor past a platform D-015 lists as supported.

What the test **does** verify is that the package now refuses such a system:

```
symbiot : Depends: libc6 (>= 2.39) but 2.36-9+deb12u14 is to be installed
```

Before `Depends` carried a version, apt installed happily and every binary then
died on `GLIBC_2.39 not found`. A refusal is the correct failure; a successful
install of something that cannot run is not.

### To finish it

Either fetch the image the spec actually names —

```sh
cd ~/.cache/symbiot-s1-vms
wget -c https://cloud-images.ubuntu.com/noble/current/noble-server-cloudimg-amd64.img \
     -O ubuntu-2404.img     # ~600 MB; a partial download is already there
./packaging/run-acceptance.sh packaging/acceptance/inc0.sh ubuntu-2404 2048 \
    "dist/symbiot_0.1.0_amd64.deb:/root/symbiot.deb"
```

— or, better for a release, build against the **oldest** supported glibc so one
package installs everywhere. D-015 lists Debian 12, so an amd64 build made on
24.04 is wrong regardless of this test. musl-static would also work but
collides with SQLCipher's C dependencies.
