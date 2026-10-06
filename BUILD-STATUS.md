# Increment 0 — what is built, what is verified, what is not

**Branch:** `build/inc-0-step-0` · `main` untouched · nothing merged.

> **This increment is gated.** `20-increments/inc-0-walking-skeleton/INCREMENT.md`
> says it "may start when the validation gate passes (D-061) and spikes S1, S2
> and S10 pass". The gate has not passed and **S2 is partial** (its mark names
> "laptop and Pi"; there is no Pi). Ek asked for it to be built anyway. D-061 is
> his call, and so is whether any of this is kept.

## Verified

| Suite | | Covers |
|---|---|---|
| `agent/symbiotd` | **63** | redaction, queue, config, normalization, storage, registry, subscriptions, health, runtime |
| `app/agent-client` | **11** | the client against `mock-agent` **and** against the real `symbiotd` |
| `tools/mocks/mock-agent` | **30** | `app-agent-protocol` v1 over a real socket |
| `app` (vitest) | **57** | the six step-1 frontend specs |
| `app/src/testkit` | **12** | the fakes and the fixture loader |
| `agent/symbiotd/tests/end-to-end.py` | **28** | the live Agent: hello, status, tools, query, subscribe, SIGTERM |
| `packaging` | **30** | the unit, the maintainer scripts, D-057 |
| `app/src/dev/bridge-check.ts` | **11** | the App's screens against the real Agent |

`tsc --noEmit` clean. `cargo test` green in debug and release.

**It runs.** `symbiotd --dev` reaches `SYMBIOTD_READY` in ~800 ms with all nine
startup stages logged, a `0660` socket, a `0600` key, an encrypted store, and
events flowing capture → redactor → queue → normalizer → store → subscribers.
`symbiot status` renders in 10 lines; `symbiot events tail` streams live events.

## Not verified, and why

| | |
|---|---|
| **The acceptance test's main clause** | "install the `.deb` on a clean VM and see live process starts" has **not** run. The binaries need **glibc 2.38**; Debian 12 has 2.36 and Ubuntu 22.04 has 2.35. What *is* verified is that the package **refuses** such a system (`Depends: libc6 (>= 2.38)`) instead of installing something that cannot run. The floor was 2.39 until a `std::process::Command` call was removed from `symbiot doctor` — that one subprocess, asking a question the kernel had already answered, pulled in `pidfd_spawnp` and raised the floor past a platform D-015 lists as supported. The remaining 2.38 is `__isoc23_strtol` from SQLCipher's C and resists compiler flags; the fix is a build container on the oldest supported distribution, as a release pipeline would do. |
| **`ebpf-process`** | **Probes written and proven in guests; not yet wired into `symbiotd`.** `agent/symbiotd-ebpf` has four tracepoint programs (execve argv, exec, fork, exit) and `agent/ebpf-probe` loads them. `packaging/acceptance/ebpf.sh` reports **14 pass / 0 fail / 2 noted** as root on Debian 12 (6.1), Ubuntu 22.04 (5.15) and Fedora 44 (6.19). The two notes: behaviour 3's `exit_code`/`signal` (needs CO-RE; the probe ships 0) and that no argument truncation happened to occur in those runs. `agent/symbiotd/src/capture.rs` is still the **`/proc` poller** and stays that way until the probes are wired in — it says so in its header, in the module health it reports, and in tests asserting it sees `sleep` and **misses** `/bin/true`. |
| **The Tauri shell** | Needs `libwebkit2gtk-4.1-dev` (119 packages, and a mesa upgrade on a live session). `tools/dev/bridge.mjs` stands in so the screens can be seen against the real Agent in a browser. |
| **redaction behaviour 7** | 20 µs p99 budget: measured 19–29 µs across identical runs on an idle machine. The spread straddles the budget, so the test reports the distribution and asserts a regression bound rather than claiming a pass. Contrast `event-queue` behaviour 1: 0.18 µs against 5 µs, a 28× margin. |
| **arm64** | Nothing has run on it. No `qemu-system-aarch64` here. This is the gap D-078 turns on. |

## Decisions this build touched

- **D-072 is now measured.** `systemd-analyze security symbiotd.service` reports
  **5.2 MEDIUM** in a guest, against the **7.9 EXPOSED** S10 measured on the unit
  as specced. The eight directives it proposed did what it said they would.
- **D-071 is implemented and tested.** `symbiot status` goes over the socket,
  never by reading `/var/lib/symbiot`, which is `0700 root`.
- **D-075 constrains the unit.** `ProtectControlGroups` is deliberately unset,
  because per-program blocking needs cgroup writes. It is listed-but-absent with
  the reason, so nobody adds it later.

## Spec changes this build owes

1. **`event.id` must say *monotonic* ULID.** A plain ULID is ordered only to the
   millisecond, and this Agent can emit hundreds per millisecond; since
   `event.id` is the store's primary key, "ordered by id" has to mean "ordered by
   when it happened" at every rate.
2. **`tools.call` arg validation needs a stated JSON Schema subset.** The spec
   says draft 2020-12; this implements the subset the descriptors use and
   **refuses** any keyword it does not implement, because a validator that skips
   an unknown keyword reports `ok` for args it never checked.
3. **`local-socket-server` behaviour 2 must say *supplementary* groups.**
   `SO_PEERCRED` gives only the primary gid, and `usermod -aG` grants a
   supplementary one — a primary-only check refuses every correctly configured
   user.
4. **`health-and-metrics` behaviour 4 should say the first sample is taken at
   start.** "Sampled every 5 s" is not "unknown for the first 5 s"; a status
   request right after boot otherwise reports `rss_mb: 0`, which reads as a
   broken metric.

## eBPF: what the kernel matrix actually showed

Run `packaging/acceptance/ebpf.sh` under `packaging/run-acceptance.sh`; it needs
no host root, because the root is in the guest.

| image | kernel | glibc | `exec.filename` | `fork.parent_pid` | `fork.child_pid` | `exit.pid` | result |
|---|---|---|---|---|---|---|---|
| debian-12 | 6.1.0-53 | 2.36 | 8 | 24 | 44 | 4 | 14/0/2 |
| ubuntu-2204 | 5.15.0-194 | 2.35 | 8 | 24 | 44 | 4 | 14/0/2 |
| fedora | 6.19.10-300.fc44 | 2.43 | 8 | **12** | **20** | 4 | 14/0/2 |

**Fedora's fork offsets differ from the other two**, which is the point: the
loader reads every offset from `/sys/kernel/tracing/events/<cat>/<name>/format`
at startup and writes them into a CFG array before attaching, so the same object
works on all three. A hardcoded offset would have read the wrong bytes on Fedora
and reported plausible garbage rather than failing — S3's finding, now exercised
rather than assumed.

Not covered, and why:

* **Host kernel 7.0**, where S3 saw the offsets move furthest, is unverified.
  `/sys/kernel/tracing` is not world-readable here and loading eBPF needs root,
  so this needs Ek to run it.
* **arm64** — no emulator on this box.
* **Ubuntu 24.04** — the image is a 14 MB partial download of ~600 MB at roughly
  4 MB/min; `wget -c` resumes it.

### One trap worth keeping

The probes failed for a while with `error parsing BPF object: error parsing ELF
data`, which reads as a bad object. The object was fine. `include_bytes!`
guarantees no alignment, and the `object` crate parses the ELF header by casting
the slice, so a misaligned one fails exactly that way; the same bytes read with
`fs::read` loaded fine, because a `Vec` is heap-aligned. Use
`aya::include_bytes_aligned!`. Worth knowing too: `Ebpf::load` parses before it
needs any privilege, so this class of failure reproduces unprivileged on the host
in seconds and never needs a VM.

