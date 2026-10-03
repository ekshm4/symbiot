# S3 — Can we attribute every connection to the right program?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S3 · **Decision touched:** —
**Specs under test:** `03-agent/02-capture-core/ebpf-network` behavior 1 (pid and process
name on every outbound connect), `ebpf-process` behaviors 4 and 7 (the `/proc`-rebuilt
table; `process.container.id` from the cgroup path)
**Pass mark:** ≥ 99% of connections attributed with pid, exe and container id; no wrong attributions
**Run:** 2026-10-03, 03:40–04:30, bare metal (Ubuntu 24.04.4, kernel 7.0.0-31)
**Time box:** 2 days · **Used:** about 50 minutes

## 1. Answer

**PASS — 166 of 166 connections attributed, 0 wrong**, once two things are in place that
the specs do not currently require. Attribution is done **in the kernel at connect time**,
not by reading `/proc` afterwards, which is the only way the short-lived cases work.

Four hard cases all attribute at 100%: a `curl` loop, a process that connects and exits
immediately, a process in its own network namespace, and **fork-without-exec** (a forked
child that never execs, so it has no exec event of its own).

Two gaps found, both fixed and measured in the spike:

| Gap | Before | After |
|---|---|---|
| A `docker run --rm` container's cgroup directory is gone before userspace can stat it | **1 of 5** containers resolved | **5 of 5** |
| A process that exec'd *before* the agent started has no cache entry | **0%** attributed | **100%** |

## 2. Numbers

Each case connects to its own destination port, so the exe seen can be checked against
the program it should have been. `with_exe` means pid **and** executable path.

| Port | Case | Conns | Attributed | Correct | Wrong | Notes |
|---|---|---|---|---|---|---|
| 19001 | `curl` in a loop | 50 | 50 (100%) | 50 | 0 | ordinary case |
| 19002 | connects then exits at once | 50 | 50 (100%) | 50 | 0 | gone before `/proc` could be read |
| 19003 | inside a docker container | 5 | 5 (100%) | 5 | 0 | **5/5** container ids, all from the kernel cache |
| 19004 | in its own network namespace | 10 | 10 (100%) | 10 | 0 | `unshare -n` |
| 19005 | **fork without exec** | 50 | 50 (100%) | 50 | 0 | all 50 via fork inheritance |
| 19006 | exec'd **before** the probes attached | 1 | 0 → **1** | 1 | 0 | 0% without priming, 100% with |

**Headline: 165/165 (100.00%) for the runtime cases, 0 wrong**, plus the pre-existing
case at 100% once primed — 166/166 overall. Kernel counters for the primed run:
`exec=305 fork_inherited=685 connect=166 connect_without_exe=0 exec_read_fail=0`.
Without priming the same counters show `connect_without_exe=1`, which is exactly the one
pre-existing process. Raw output: `logs/s3-noprime.txt`, `logs/s3-prime.txt`, `logs/s3-full.txt`.

**How it works** (and why each piece is needed):

- `sched_process_exec` caches `pid -> exe` in an LRU map, reading the exe from the
  tracepoint's `__data_loc filename` field.
- `sched_process_fork` copies the parent's entry to the child. Case 19005 shows
  `inherited=50`, i.e. **every one** of those 50 connections was attributed only because
  of this hook; without it they would all be unknown.
- `tcp_connect` joins against the cache **in the kernel**, while the process is still
  alive, and ships the exe with the event. This is what makes 19002 work.
- `cgroup:cgroup_mkdir` caches `cgroup id -> cgroup path` at creation, so a container
  that has already exited can still be named.
- At startup the loader primes the exec cache from `/proc` (144 processes here).

## 3. What surprised me

1. **Reading `/proc` for container ids is a race, not a lookup.** `ebpf-process`
   behavior 7 says container id comes "from their cgroup path", which reads as a
   filesystem lookup. For `docker run --rm` the cgroup directory is deleted when the
   container exits, so the lookup found **1 of 5**. Caching `cgroup_mkdir` in the kernel
   found **5 of 5**, every one from the cache rather than the filesystem.
2. **Tracepoint field offsets move between kernels.** On 7.0 `sched_process_fork` uses
   `__data_loc` for the comm fields, putting `parent_pid` at offset 12 and `child_pid` at
   20. On 5.15 the comms are inline `char[16]`, putting them at 24 and 44. Hardcoding
   either set silently reads the wrong field on the other kernel — no error, just wrong
   pids. The spike reads `/sys/kernel/tracing/.../format` at startup and passes the
   offsets in through a map.
3. **The first real verifier limit the spikes have hit.** Passing those offsets through a
   map makes them unbounded as far as the verifier is concerned, so using one in context
   pointer arithmetic is rejected outright: *"math between ctx pointer and register with
   unbounded min value is not allowed"*. It needs an explicit clamp
   (`if off > 64 { return }`) before use. S1 found no verifier trouble because its
   programs were trivial; this is what the real thing looks like.
4. **"A long hex string means a container" is wrong on a desktop.** My first matcher took
   any 12+ hex run in the cgroup path and happily reported GNOME Terminal as a container:
   `vte-spawn-20e0da60-781a-4f01-8f6f-e57017a545d0.scope`. Every non-container case
   showed a container id. A container id needs either a full 64-hex segment or a known
   runtime prefix (`docker-`, `crio-`, `libpod-`, `cri-containerd-`).
5. **Every agent restart is a pre-existing-process problem.** The exec cache starts
   empty, so until it is primed, the browser the user opened at login is unattributable.
   On a desktop that is the *common* case, not an edge case. `ebpf-process` behavior 4
   already specifies a `/proc`-rebuilt table — but for `process.lineage`, and nothing in
   `ebpf-network` says attribution uses it.

## 4. Scope consequence

**No decision needed; four spec additions, all in `03-agent/02-capture-core`.**

1. **`ebpf-network` behavior 1 should say where the process name comes from.** It
   promises "pid, process name" on every connect but not how, and the how is the whole
   difficulty: the join must happen in the kernel at connect time against a cache primed
   from `/proc` at startup and maintained by exec **and fork**. Written as it is now, the
   obvious implementation (read `/proc/<pid>/exe` when the event arrives) fails exactly
   the cases the spike row cares about.
2. **Add fork inheritance explicitly.** Nothing currently requires it, and without it
   every fork-without-exec connection is unattributed — 50 of 165 connections in this
   spike, and in real life every forking server.
3. **Rewrite `ebpf-process` behavior 7.** "Processes inside a container get
   `process.container.id` from their cgroup path" should become: the cgroup id is
   captured with the event and resolved through a cache populated at `cgroup_mkdir`,
   because the cgroup directory may already be gone. Also state what a container id is
   (64-hex, or a known runtime prefix) so nobody ships the 12-hex heuristic.
4. **Say what "unknown program" means and when it appears.** The row's fallback is to
   show "unknown program" rather than guess. On this evidence the only cases that reach
   it are: an unprimed cache after restart, and LRU eviction under heavy process churn.
   Both are bounded and worth naming.

**Honest limits of this spike:**

- **Flatpak is untested** — the row names it and it is not installed on this machine. A
  network-namespace case (`unshare -n`) stands in for the isolation aspect, which is not
  the same thing: Flatpak's cgroup and `/proc` view differ again.
- **podman, crio and containerd are untested.** The matcher knows their prefixes; nothing
  exercised them.
- **TCP only.** The row says "every connection"; `tcp_connect` is covered and UDP/DNS
  attribution (`ebpf-dns` behavior 3, attributing queries through `systemd-resolved`) is
  not. That is the most important untested piece, because the stub-resolver hop is
  explicitly called out in the spec as hard.
- **No churn test.** The exec cache is a 16,384-entry LRU. Under heavy process churn an
  entry could be evicted between exec and connect; nothing here measured that, and it is
  the mechanism behind any real-world miss.
- **Container pid translation is not addressed.** The host tgid is reported; a pid inside
  a pid namespace is a different number, and the App shows "pid".
- **`other connections: 0`** — the box was idle at 04:00, so these are synthetic
  workloads only, not a sample of real desktop traffic.

## 5. What it would take to turn a fail into a pass

It passed. If attribution regresses, the order to check:

1. **Is the cache primed?** An unprimed restart looks like a broad, mysterious
   attribution failure concentrated on long-running programs.
2. **Is fork inheritance attached?** Losing it fails only forking programs, which looks
   like a per-application bug rather than a capture bug.
3. **Are the tracepoint offsets right for this kernel?** Wrong offsets produce plausible
   but wrong pids — the worst failure mode here, and silent.
4. **Is the LRU big enough** for the machine's process churn?

## How to reproduce

```
cd spikes/S3 && ./build.sh x86_64
sudo ./out/s3-x86_64 --seconds 180 --reps 50            # the gap: pre-existing process unattributed
sudo ./out/s3-x86_64 --seconds 180 --reps 50 --prime    # the fix: 166/166
sudo ./out/s3-x86_64 --reps 5 --no-docker --verbose     # per-connection detail
```

Needs root, and `docker` for case 19003 (the daemon was started for this run and stopped
afterwards; the host had it installed but inactive). Ends in one `S3_SUMMARY {...}` line.

**Ek reviews this before the results log in `10-discovery/FEASIBILITY-SPIKES.md` §3 is
filled in — that is a separate docs PR.** Spike code is never merged into product code.
