> **This file is history, not status.** Everything below describes Increment 0
> as it stood *before* the frontend replacement, and parts of it are now wrong
> (the alert inbox persists; the Agent serves 45 tools; the frontend is the
> supplied React app).
>
> For where the build actually is, read, in this order:
> **`docs/GPT-HANDOFF.md`** (current behaviour, startup, verification and the
> enumerated limitations), then **`README.md`** ("Connected capabilities" and
> "Current limitations"), then this file for the increment-0 archaeology —
> the kernel matrix, the glibc floor and the traps worth keeping.

# Increment 0 — what is built, what is verified, what is not (historical)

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
| `app/src/dev/bridge-check.ts` | **30** | the App's screens against the real Agent (11), and `agent-client` behaviours 1, 2, 4 and 5 straight onto the live socket (19) |

`tsc --noEmit` clean — **and since 2026-10-07 that finally means something.**
`app/tsconfig.json` had `include: ["src/**/*.ts"]` with no `jsx` option, so the
typecheck covered **no `.tsx` file at all** and no `.ts` file imported one. Every
"tsc clean" claim before this date, in this file and in commit messages, was true
as run and covered zero components. With `jsx: react-jsx`, `src/**/*.tsx`,
`vite/client` and `DOM.Iterable` added it surfaced four real errors (an unsound
`as` cast, an unused import against the repo's own `noUnusedLocals`, and two
`NodeListOf` iterations), all now fixed. Verified by putting a deliberate type
error in `App.tsx` and confirming it is caught. `cargo test` green in debug and release.

**`bridge-check.ts` had never actually been run.** It was in the table above on
the strength of having been written: nothing invoked it, and its 11 checks were
unevidenced. It is now `npm run check:bridge` in `app/package.json`, it refuses
to run at all when no Agent is listening (printing how to start one) rather than
reporting an empty suite as clean, and it has been run against a live
`symbiotd --dev`: **30 passed, 0 failed**. The 19 new checks are the four
`agent-client` behaviours increment 0 pulls, observed on the real socket rather
than through the bridge — the bridge does the handshake itself and re-shapes
every method into HTTP, so behaviours 1, 2, 4 and 5 are invisible from the far
side of it.

**It runs.** `symbiotd --dev` reaches `SYMBIOTD_READY` in ~800 ms with all nine
startup stages logged, a `0660` socket, a `0600` key, an encrypted store, and
events flowing capture → redactor → queue → normalizer → store → subscribers.
`symbiot status` renders in 10 lines; `symbiot events tail` streams live events.

**The acceptance test's main clause now passes.** "Install the `.deb` on a clean
VM and see live process starts" ran for the first time on 2026-10-06 and reports
**17 pass / 0 fail / 1 noted** on both Debian 12 (6.1, glibc 2.36) and Ubuntu
22.04 (5.15, glibc 2.35) — including `symbiot events tail` streaming 20 live
process events from the eBPF probes, and a non-root member of group `symbiot`
getting the real status through the socket (D-071). It had never run before
because the package's glibc floor was above every image available; see the
glibc section below.

`ebpf-process` **was** in the table below and no longer is: it is implemented,
live in `symbiotd`, and verified on three kernels. See "eBPF: what the kernel
matrix actually showed" and "Behaviour 3 without CO-RE" further down.

**The Tauri shell exists and runs.** `npm run app:dev` (or
`tools/dev/app.sh`) builds `app/src-tauri` and opens a real, frameless,
hot-reloading window. It was recorded here as blocked on
`sudo apt install libwebkit2gtk-4.1-dev`; that was wrong — only the -dev
packages were missing, the runtime library was already installed, and
`apt-get download` needs no root. `tools/dev/tauri-sdk.sh` builds the SDK into
a throwaway sysroot.

What is still NOT proven about it: nothing drives the window automatically. The
two titlebar tests the tracker marks `e2e` — `titlebar_drag_and_dblclick` and
`resize_edges` — still have only component tests against a mocked window API.
A shell existing is not an e2e harness, so those stay skipped.

`npm run dev` remains `vite`: a browser tab, with `createFakeWindowApi` and no
window. That is correct and is how the jsdom tests and the dev bridge work.

## Not verified, and why

| | |
|---|---|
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
| debian-12 | 6.1.0-53 | 2.36 | 8 | 24 | 44 | 4 | 19/0/0 |
| ubuntu-2204 | 5.15.0-194 | 2.35 | 8 | 24 | 44 | 4 | 19/0/0 |
| fedora | 6.19.10-300.fc44 | 2.43 | 8 | **12** | **20** | 4 | 19/0/0 |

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

## The eBPF feature flag, and why packaging enforces it

`symbiotd`'s `ebpf` cargo feature is **off by default**, because building the
probes needs a nightly toolchain and `bpf-linker`, and a plain
`cargo build` on a stable toolchain has to keep working.

That default is wrong for a package. An Agent built without it starts, reports
`capture: capturing`, and silently runs the poller — which misses precisely the
short-lived processes the capture exists to catch. So `packaging/build-deb.sh`
**refuses to package** a `symbiotd` that does not contain the eBPF module
string. The refusal is verified in both directions: a default build is rejected,
not merely an eBPF build accepted.

Two acceptance scripts, both needing no host root:

| script | what it answers |
|---|---|
| `packaging/acceptance/ebpf.sh` | do the probes work on this kernel? |
| `packaging/acceptance/ebpf-wired.sh` | does **`symbiotd`** actually use them? |

The second is the one that would catch a regression to the poller, and its
decisive check is the short-lived process.

### Still blocked: the dpkg acceptance matrix

`packaging/acceptance/inc0.sh` is dpkg-based and **cannot run on any image we
have**. The package's glibc floor is **2.38**; Debian 12 is 2.36 and Ubuntu
22.04 is 2.35, and Fedora 44 (2.43) has no dpkg. So the eBPF wiring was proven
on Fedora instead.

Narrowed this session — exactly **one** symbol pins the floor:

```
__isoc23_strtol (GLIBC_2.38)   <- sqlcipher's sqlite3.o, via libsqlite3-sys
```

glibc redirects `strtol` to it only under `__STDC_VERSION__ > 201710L`, and in
isolation `-std=gnu17` suppresses it on this gcc (13.3, which already defaults
to gnu17). But neither `CFLAGS` nor `CFLAGS_x86_64_unknown_linux_gnu` reaches
that compile — a forced rebuild of `libsqlite3-sys` shows no `-std` on any
command line and keeps the symbol. So the flag is not the lever here.

The route that will work is building in a container with an older glibc, which
also removes the need to chase this. **The musl-static route is closed**: the
pure-Rust crates cross-compile fine (`probe-test` does), but SQLCipher is C and
needs `x86_64-linux-musl-gcc`, which is not installed and needs root to install.

## Behaviour 3 without CO-RE

The exit code and the killing signal shipped as 0 for a while, on the reasoning
that `task_struct->exit_code` is not exposed by the exit tracepoint and the task
is gone before userspace could read it. Both are true, and both were the wrong
conclusion: two other tracepoints publish the same facts in their format files.

* `syscalls/sys_enter_exit_group` — `error_code` is the status, and every normal
  exit goes through `exit_group`, a `return` from `main` included.
* `signal/signal_generate` — `sig` and the target `pid`, for a process that dies
  by signal and so never reaches `exit_group`.

A per-pid record carries whichever arrived, and `exit_group_seen` decides between
them: a process that reached `exit_group` chose to end, so a SIGCHLD or a handled
SIGTERM it was sent earlier must not be reported as having killed it.

Both programs are **optional**. A kernel that does not publish their fields loses
one field rather than losing process capture, the loader reports which programs
attached, and an optional program whose offsets did not resolve is **not
attached** — it would otherwise read offset 0 and ship whatever sits at the start
of the tracepoint record, which looks exactly like data.

### The bug this uncovered

`field_offset` matched a field name as a **suffix**, so `pid` resolved to
`common_pid` at offset 4. Every format file begins with `common_pid`, so the
lookup never failed; it returned the wrong field, and the wrong field was a real
pid. Signals were recorded against the process that **sent** them. `exit.pid` was
wrong the same way — 4 instead of 24 — and nothing noticed, because the exit
program takes its pid from `bpf_get_current_pid_tgid` and never reads that slot.

The suffix rule was there to handle `char comm[16]`, whose last token is `16`. The
fix drops numeric tokens instead of accepting any suffix. The matcher is now
`parse_offset`, split out of the file-reading code so it can be tested, with 8
tests built from real format text from the matrix kernels.

The lesson that generalises: a lookup that cannot fail is not therefore correct.
Both wrong answers here were plausible small integers.

### Two checks that used to prove nothing

`ringbuf_loss_reported` was a hardcoded `"ok"` that printed whatever
`ringbuf_full` happened to be — always 0, because nothing had ever filled the
ring. `args_truncated_and_redacted` printed "truncation seen this run: false"
and passed. Neither path had executed in any run on any kernel.

Both now induce the condition. An 8000-byte argv (40 arguments of 200) against
16 slots of 256 makes the event carry the truncation flag, and a flood of 800
execs with nothing draining takes `ringbuf_full` from 0 to **624** on all three
kernels. The flood runs last, after every other assertion, because its purpose
is to destroy events the earlier checks need.

The generalisable part: **a check that cannot fail is not a check.** Both of
these reported success for runs in which the thing they describe never happened.

## Unmerged work in progress

**02-backend/02-ai-engine source exists but has NEVER EXECUTED.** About 850
lines on branch `worktree-agent-a9935fcd59e8a2e4a`, commit `073fde4`:
`app/src/services/ai/{ports,permissions,injection,guard}.ts` plus
`patterns/injection.v1.json`. **Zero of that spec's 40 tests are written.** It
is deliberately not merged: nothing imports it, so on the main branch it would
read as finished while no behaviour has been demonstrated. Its own comments
state intent, not evidence — do not cite them.

Two things recorded with it, for whoever picks it up:

* The engine belongs OUTSIDE `app/src/features/ai/`. `assistant.test.tsx`'s P3
  block source-scans every non-test file under `features/ai/**` and fails on the
  literal strings `AgentClient`, `ActionUI`, `proposeTool`, `.confirm(` and
  `agent.call` — so an engine placed there could not name those types even in an
  import. `SECTION.md` says `app/src/services/ai/`; `ai-runtime/tech.md` and
  `explain-this/tech.md` name paths under `features/ai/`. That contradiction
  needs settling in the docs.
* `guard.ts` claims in a comment that its redaction prefix table matches
  `agent/symbiotd/src/redact.rs`. Nothing checks that. It is an unverified
  claim, and the kind that silently drifts.

## ebpf-network and ebpf-dns: the specs' approach does not work here

Research from the capture-core agent, kept because it is the bulk of the value
and it contradicts the tech specs:

**`aya-ebpf` 0.1 has no CO-RE field relocation** — no `bpf_core_read!`
equivalent. So the tech specs' `tcp_connect` / `inet_csk_accept` /
`udp_sendmsg` kprobes **cannot read `struct sock` fields at all**, and any
design needing a kernel struct offset is dead on arrival. This is the same
constraint that made behaviour 3's exit code use two tracepoints instead.

The CO-RE-free route, which fits the existing `parse_offset` + CFG-array
pattern exactly:

* **TCP** — the `sock/inet_sock_set_state` tracepoint publishes `family`,
  `protocol`, `sport`, `dport`, `saddr`, `daddr`, `saddr_v6`, `daddr_v6`,
  `oldstate`, `newstate`, `skaddr` in its format file. One program gives all
  four events from the state transitions: CLOSE→SYN_SENT is an outbound
  connect, SYN_RECV→ESTABLISHED an inbound accept, CLOSE→LISTEN a
  `network/start`, →CLOSE a `network/end`.
* **The accept trap** — SYN_RECV→ESTABLISHED fires in *softirq* context, so
  `bpf_get_current_pid_tgid` returns whatever was interrupted, NOT the
  accepting process. Attribute through a listener table keyed on local port,
  filled at the LISTEN transition, which does fire in the `listen()` caller's
  context.
* **Byte totals** have no tracepoint. Optional kprobes on `tcp_sendmsg`
  (arg0 = sk, arg2 = size) and `tcp_cleanup_rbuf` (arg0 = sk, arg1 = copied)
  work without CO-RE because the sock pointer is only an opaque key matching
  `skaddr`. Optional, so a kernel without them loses one field rather than
  all capture.
* **UDP and DNS** have no usable tracepoint either. Use syscall tracepoints
  with user-memory reads — `sys_enter_socket`/`sys_exit_socket` for
  fd→(family, type), `sys_enter_connect` for fd→peer, then `sys_enter_sendto`
  and `sys_enter_recvfrom`/`sys_exit_recvfrom`. That is syscall ABI, not
  internal structs.
* **`stub_attribution` then falls out for free**: capture happens in the asking
  process's own syscall context, so a query to 127.0.0.53 is attributed to the
  asker rather than to systemd-resolved.
* `probe-test` should generate its own traffic (a loopback listener and a raw
  UDP socket to 127.0.0.53:53) rather than depend on the guest's resolver.
  Note behaviour 5 means the kernel emits loopback and **userspace** filters
  it, so raw-event checks still see it.
* A minimal DNS wire parser is the clean-room option over `hickory-proto`, and
  `parser_fuzz_safe` is the test that makes it safe.

Still undecided for the rules engine: `rule-format` v1 needs a YAML parser
with line numbers and an RE2-style matcher for `op: regex`. Only `regex`
resolves offline here. A hand-written YAML subset and a regex subset that
REFUSES unsupported syntax at compile time is the suggested route — decide
before starting, not halfway through.

