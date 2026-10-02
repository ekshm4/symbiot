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

`dmesg` on every guest: **no BPF or verifier messages at all.** Raw output per target
in `logs/` (`<target>.txt`, `-facts.txt`, `-dmesg.txt`), each ending in an
`S1_SUMMARY {...}` JSON line.

Guests: 2 vCPU, 2 GB, `qemu-system-x86_64 8.2.2 -enable-kvm -cpu host`, official cloud
images verified against published checksums (Debian SHA512, Ubuntu SHA256, Fedora SHA256).

### Capability sub-test (not required by the row, run because it was cheap)

Same binary, no root, `cap_bpf,cap_perfmon,cap_sys_resource=ep` only:

| Probe type | Result without root |
|---|---|
| `tcp_connect`, `udp_sendmsg` (kprobe) | **attach OK**, events flow |
| `sched_process_exec/exit` (tracepoint) | **FAILED** — `IOError("tracefs not found")` |

Cause, confirmed on the host: `/sys/kernel/tracing` is `drwx------ root root`. Attaching
a tracepoint *by name* reads
`/sys/kernel/tracing/events/sched/sched_process_exec/id`, and that is a **file-permission**
check, which `CAP_BPF` and `CAP_PERFMON` do not satisfy. Also noted:
`kernel.unprivileged_bpf_disabled = 2`, `kernel.perf_event_paranoid = 4`.

## 3. What surprised me

1. **5.15 was the fastest to pass, not the hardest.** It attached everything on the
   first attempt. The slower 92 ms is cloud-init still churning, not verifier work.
2. **No verifier output at all on any kernel.** I expected at least warnings on 5.15.
   The three probe types here stay well inside the old verifier's limits — they are
   small, loop-free, and read a handful of fixed offsets. The spike's stated risk
   likely applies to larger programs (CO-RE-heavy, loops, big state machines), so it is
   **not retired for the real capture core** — only for probes of this shape.
3. **Root is needed for tracepoints, but not for kprobes.** This contradicts the
   natural reading of "drops to a fixed capability set" and is the most useful thing
   the spike found (see §4).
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

**The capability keep-set needs a decision.** `03-agent` says the Agent starts as root
and drops to a fixed capability set. As measured, that keep-set cannot attach
tracepoints. Three ways out, cheapest first:

1. **Use raw tracepoints** (`BPF_PROG_TYPE_RAW_TRACEPOINT` / `bpf_raw_tracepoint_open`,
   `aya::programs::RawTracePoint`). It attaches through the `bpf()` syscall and never
   touches tracefs, so `CAP_BPF` + `CAP_PERFMON` suffice. **Recommended** — it removes
   a privilege requirement instead of adding one.
2. Attach the tracepoints **before** dropping privileges and keep only the link FDs.
   Works, but every later re-attach needs root again.
3. Add `CAP_DAC_OVERRIDE` to the keep-set. Cheapest to write, worst to defend — it is
   a blanket override of file permissions.

This is the same family as the already-flagged mismatch that route probes need
`CAP_NET_RAW`, which is not in the keep-set either. Both belong in one decision about
what the keep-set actually is, with a behavior per capability saying why it is there.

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
