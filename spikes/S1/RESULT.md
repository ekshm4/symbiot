# S1 — Do aya eBPF programs load and pass the verifier on every D-015 platform?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S1 · **Decision touched:** D-015
**Run:** 2026-10-03, 00:44–01:15 · **Time box:** 3 days · **Used:** under one hour
**Pass mark:** loads and emits events on ≥ 4 of 5 platforms; any failure has a known fix

## 1. Answer

**PASS.** Four of four x86_64 platforms load all probes, attach them, and emit every
event kind. No verifier rejection anywhere, on any kernel, including 5.15 — the case
D-015 is most exposed on. The Pi 4 (arm64) rows are **not run**: they need hardware
Ek has to supply. The arm64 binary and a run script are ready for that.

The spike's premise — "Little Snitch for Linux reports verifier limits below kernel
6.12" — **did not reproduce** for these three probe types.

## 2. Numbers

All four probes (`sched_process_exec`, `sched_process_exit` tracepoints;
`tcp_connect`, `udp_sendmsg` kprobes) attached on every target.

| Target | Kernel | BTF | load+attach | Events seen (20 s) | Result |
|---|---|---|---|---|---|
| Ubuntu 22.04.5 LTS (QEMU/KVM) | 5.15.0-194-generic | yes, 5,284,488 B | **92 ms** | exec 166, exit 268, tcp 5, dns 18, udp 13 | pass |
| Debian 12 bookworm (QEMU/KVM) | 6.1.0-53-cloud-amd64 | yes, 4,112,879 B | **27 ms** | exec 2, exit 4, tcp 1, dns 2, udp 2 | pass |
| Fedora 44 Cloud (QEMU/KVM) | 6.19.10-300.fc44 | yes, 6,823,041 B | **47 ms** | exec 1, exit 5, tcp 1, dns 2, udp 4 | pass |
| Ubuntu 24.04.4 LTS (bare metal) | 7.0.0-31-generic | yes | **52 ms** | exec 1, exit 1, tcp 1, dns 1, udp 2 | pass |
| Pi 4 — Ubuntu Server arm64 | — | — | — | — | **not run** (no hardware) |
| Pi 4 — Raspberry Pi OS | — | — | — | — | **not run** (no hardware) |

`dmesg` on every guest: **no BPF or verifier messages at all.** *(Corrected in §6:
no verifier rejection or BPF error, which is the claim that matters; Debian 12
does print three benign informational BPF lines at boot.)* Raw output per target
in `logs/` (`<target>.txt`, `-facts.txt`, `-dmesg.txt`), each ending in an
`S1_SUMMARY {...}` JSON line.

Guests: 2 vCPU, 2 GB, `qemu-system-x86_64 8.2.2 -enable-kvm -cpu host`, official cloud
images verified against published checksums (Debian SHA512, Ubuntu SHA256, Fedora SHA256).

### Capability sub-test (not required by the row, run because it was cheap)

Two capability sets were tried, both as a non-root user via `setcap`:

| Capability set | kprobes | tracepoints |
|---|---|---|
| The keep-set `03-agent/01-runtime/process-and-privileges` behavior 3 actually specifies — `cap_bpf, cap_perfmon, cap_sys_admin, cap_net_admin, cap_sys_ptrace, cap_dac_read_search, cap_kill, cap_sys_resource, cap_chown, cap_fowner` | **attach OK** | **attach OK** |
| A narrower `cap_bpf, cap_perfmon, cap_sys_resource` | attach OK | **FAILED** — `IOError("tracefs not found")` |

**The documented keep-set is sufficient: the whole spike runs with no root at all.**
Evidence in `logs/host-keepset.txt` (full keep-set) and `logs/host-caps-only.txt`
(narrow set).

Why the narrow set fails, confirmed on the host: `/sys/kernel/tracing` is
`drwx------ root root`, and attaching a tracepoint *by name* reads
`/sys/kernel/tracing/events/sched/sched_process_exec/id`. That is an ordinary
file-permission check, which `CAP_BPF` and `CAP_PERFMON` do not affect —
`CAP_DAC_READ_SEARCH`, which the real keep-set has, is what bypasses it. Also noted:
`kernel.unprivileged_bpf_disabled = 2`, `kernel.perf_event_paranoid = 4`.

## 3. What surprised me

1. **5.15 was the fastest to pass, not the hardest.** It attached everything on the
   first attempt. The slower 92 ms is cloud-init still churning, not verifier work.
2. **No verifier output at all on any kernel.** I expected at least warnings on 5.15.
   The three probe types here stay well inside the old verifier's limits — they are
   small, loop-free, and read a handful of fixed offsets. The spike's stated risk
   likely applies to larger programs (CO-RE-heavy, loops, big state machines), so it is
   **not retired for the real capture core** — only for probes of this shape.
3. **`CAP_DAC_READ_SEARCH` is load-bearing for tracepoints, and nothing says so.**
   The keep-set works, but only because of that one capability: name-based tracepoint
   attach is a *file read* under `/sys/kernel/tracing`, which is `0700 root`. Trim that
   capability from the keep-set and the process probes stop attaching, with an error
   ("tracefs not found") that points nowhere near the cause. I found this by testing a
   narrower set first and misreading the result as a gap in the spec; the spec is fine.
4. **`bpf-linker` can no longer be `cargo install`ed here.** 0.11.1 needs `llvm-sys`
   231 (LLVM 23.1) and Ubuntu 24.04 ships LLVM 18, so the build fails on
   `could not find llvm-config`. The project's own README now calls `cargo install` "NOT
   recommended". The prebuilt static musl release binary works and matches this rustc's
   LLVM 23.1.1 exactly.
5. **`rustup` here is the distro package** with shims in `/usr/bin` and no
   `~/.cargo/bin`, so tool binaries go in `~/.local/bin`.
6. **rustup's retries restart the download from zero**, so the ~150 MB nightly `rustc`
   tarball never finished on a resetting link. Fetching it with `wget -c` and serving a
   rewritten manifest from a local mirror fixed it in one pass.

## 4. Scope consequence

**D-015 needs no change.** "Linux 5.15+ with BTF" is supported by evidence on 5.15,
6.1, 6.19 and 7.0. BTF was present and large on every image tested — no distro needed
a kernel swap. Two gaps to state plainly rather than imply:

- **Arch is named in D-015 but was not tested** (it is not in the S1 row's list either).
  Either add it to the row or drop the claim.
- **arm64 is wholly untested.** D-015 promises aarch64; S1 cannot support that claim yet.
  Until a Pi 4 runs it, the arm64 half of D-015 rests on nothing.

**The capability keep-set does not need a decision — it needs a comment.** As measured,
the keep-set in `process-and-privileges` behavior 3 attaches everything with no root.
Two things are worth writing down next to it:

- **Why `CAP_DAC_READ_SEARCH` is in the set.** Today it reads as a general convenience.
  It is in fact what makes tracepoint attach work at all, and removing it breaks the
  process probes in a way the error message does not explain.
- **Raw tracepoints would remove the dependency.** `BPF_PROG_TYPE_RAW_TRACEPOINT` /
  `bpf_raw_tracepoint_open` (`aya::programs::RawTracePoint`) attaches through the
  `bpf()` syscall and never touches tracefs, so the capture core would not need
  `CAP_DAC_READ_SEARCH` for probes at all. That is an **optimisation to consider**, not
  a fix for a defect — worth raising when the capture core is built, since a smaller
  keep-set is easier to defend.

The separately-flagged mismatch stands on its own: route probes need `CAP_NET_RAW`,
which the keep-set does not contain. That one is a real gap and still needs a decision.

**Note for S2.** All numbers above are from KVM guests. They say nothing about CPU, RSS
or p99 latency; S2 must run on bare metal and on the Pi.

## 5. What it would take to turn a fail into a pass

Nothing to fix — it passed. What is still owed:

- **Pi 4 (arm64):** `out/s1-aarch64` is built and ready. `./run-on-pi.sh <host>` copies
  it over and runs it; or by hand: `scp out/s1-aarch64 pi@<host>:/tmp/s1 && ssh pi@<host>
  'chmod +x /tmp/s1 && sudo /tmp/s1 --seconds 20 --exercise'`. Paste the `S1_SUMMARY`
  line back. If it fails there, the fallback in the row stands: recommend Ubuntu
  Server on the Pi and drop the Raspberry Pi OS claim.
- **Re-test when the capture core grows.** These probes are far smaller than the real
  thing. The verifier risk should be re-checked on 5.15 when per-event CO-RE reads,
  maps and rate limiting land — S1's pass covers probe *types*, not the final programs.

## 6. Reproduced 2026-10-03, on a committed harness

When this spike ran, its guest harness lived in a session scratchpad and was
never committed, so §"How to reproduce" could not actually be followed — a gap
recorded as `10-discovery/FEASIBILITY-SPIKES.md` §3.1 item 32. That harness now
exists (`run-guest.sh`, shared with S4, S9's sibling spikes S11 and S12) and
`guest/s1-verify.sh` is the guest half. Re-running both cached x86_64 images
against it:

| | recorded above | re-run 2026-10-03 |
|---|---|---|
| Debian 12 — kernel | 6.1.0-53-cloud-amd64 | **same** |
| Debian 12 — BTF size | 4,112,879 B | **4,112,879 B** |
| Debian 12 — probes attached | 4 of 4 | **4 of 4**, `pass: true` |
| Debian 12 — load+attach | 27 ms | 32 ms |
| Ubuntu 22.04 — kernel | 5.15.0-194-generic | **same** |
| Ubuntu 22.04 — BTF size | 5,284,488 B | **5,284,488 B** |
| Ubuntu 22.04 — probes attached | 4 of 4 | **4 of 4**, `pass: true` |
| Ubuntu 22.04 — load+attach | 92 ms | 70 ms |

The BTF sizes match to the byte, which confirms the same images and kernels.
Load+attach differs by 20–30% in both directions, which is run-to-run variance on
a single sample — the figures above should be read as "tens of milliseconds", not
as precise.

**One correction to this write-up.** §2 says "`dmesg` on every guest: **no BPF or
verifier messages at all.**" That is too strong. A Debian 12 boot prints **three**
lines mentioning BPF — a Spectre V2 `IBPB for BPF` notice, `LSM support for eBPF
active`, and a systemd banner containing `-BPF_FRAMEWORK` — none of which comes
from the verifier or from this spike. Ubuntu 22.04 prints none. The claim the
spike actually needs is **no verifier rejection and no BPF error**, and that holds:
**0 such lines on either image.** The verification script now separates the two,
and the stronger sentence should not be quoted as-is.

Fedora 44 was not re-run (one guest at a time, and it was the third of three);
its original row stands unverified by this harness.

## How to reproduce

```
cd spikes/S1 && ./build.sh x86_64          # needs nightly + rust-src + bpf-linker on PATH
sudo ./out/s1-x86_64 --seconds 12 --exercise
```

Toolchain actually required on this machine (all user-level, no apt, no system LLVM):

```
rustup toolchain install nightly --component rust-src --profile minimal
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl
# prebuilt bpf-linker; cargo install needs LLVM 23.1, which Ubuntu 24.04 does not ship
wget https://github.com/aya-rs/bpf-linker/releases/download/v0.11.1/bpf-linker-x86_64-unknown-linux-musl.tar.zst
tar --zstd -xf bpf-linker-*.tar.zst && install -m755 bpf-linker ~/.local/bin/
```

The guest harness lives in the session scratchpad, not in the repo (it is throwaway even
by spike standards): cloud images in `~/.cache/symbiot-s1-vms/`, one qcow2 overlay plus
a `xorriso`-built NoCloud seed ISO per guest, SSH on a forwarded port, 2 GB / 2 vCPU,
one guest at a time because this machine has ~3.9 GB free.

**Ek reviews this before the results log in `10-discovery/FEASIBILITY-SPIKES.md` §3 is
filled in — that is a separate docs PR.** Spike code is never merged into product code.
