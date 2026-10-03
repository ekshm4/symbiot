# S2 — Can the capture layer stay inside its budget?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S2 · **Decision touched:** —
**Budget under test:** `03-agent/02-capture-core/SECTION.md` — < 1.5% of one core average
on normal desktop use, < 40 MB RSS, p50 < 1 ms, p99 < 20 ms (Pi 4: < 4%), plus
`performance-budget` behavior 4 — the `flood` fixture keeps CPU < 25% of one core and
returns to baseline within 5 s.
**Run:** 2026-10-03, 01:20–02:20, bare metal (Ubuntu 24.04.4, kernel 7.0.0-31, 8 cores,
7.7 GB RAM) · **Time box:** 2 days · **Used:** about an hour

## 1. Answer

**PASS on the laptop.** Every budget line is met, and the `flood` profile is handled
with no drops at all. The Pi 4 (< 4%) is **not run** — no hardware, same gap as S1.

One qualification that matters more than the pass: **the budget number is not
meaningful without a stated event rate.** Per-event cost varies 6.6× with the event
rate on the same machine, so "< 1.5% of one core" can be met or missed by choosing a
workload. The spec should name the reference rate and the measurement method (§4).

## 2. Numbers

### Against the budget

| Budget line | Target | Measured | Verdict |
|---|---|---|---|
| CPU, normal desktop (~200 events/s) | < 1.5% of one core | **1.02%** (median of 3 A/B pairs: 0.55, 0.61, 0.62 core-s per 60 s) | pass, ~0.5 pp headroom |
| CPU, `flood` 50k/s for 10 s | < 25% of one core | **5.7%** (exact, kernel counters) / 6.2% including userspace drain | pass, wide margin |
| RSS | < 40 MB | **13.7 MB** peak under flood (9.8 MB idle) + 4 MB ring buffer | pass |
| Latency p50 | < 1 ms | **121 µs** normal, 2–6 µs under flood | pass |
| Latency p99 | < 20 ms | **149 µs** normal, 57–103 µs under flood | pass |
| Flood recovery | within 5 s | **652 ms** (reproduced on every flood run) | pass |
| Flood event loss | (not specified) | **zero** ring-buffer drops; 500,016 generated → 500,017–500,027 captured | pass |
| Pi 4 CPU | < 4% | **not run** | no hardware |

### Per-event BPF cost, measured with the kernel's own counters

`kernel.bpf_stats_enabled=1`, read via `bpftool prog show -j`. This is exact per
program, unlike A/B subtraction (§3.4).

| Workload | Program | Events | BPF CPU | Per event |
|---|---|---|---|---|
| UDP 50,000/s | `udp_sendmsg` kprobe | 500,016 | 0.5703 core-s | **1,141 ns** |
| UDP 50,000/s, limits on | `udp_sendmsg` kprobe | 500,016 | 0.2437 core-s | **487 ns** |
| UDP 1,000/s | `udp_sendmsg` kprobe | 10,000 | 0.0755 core-s | **7,550 ns** |
| UDP 200/s | `udp_sendmsg` kprobe | 2,000 | 0.0150 core-s | **7,475 ns** |
| fork/exec ~2,450/s | `sched_process_exec` tp | 24,481 | 0.0403 core-s | **1,647 ns** |
| fork/exec ~2,450/s | `sched_process_exit` tp | 24,488 | 0.0373 core-s | **1,523 ns** |

`bpf_stats` itself adds two timestamps per call, so these figures are slightly
pessimistic (tens of ns).

### Wakeup strategy — the real cost driver at desktop rates

Same 200 events/s workload, 60 s, probes-off baseline 1.08–1.11 core-s subtracted:

| Submit flags | Drain interval | Capture CPU | p50 | p99 | Meets p50 < 1 ms? |
|---|---|---|---|---|---|
| adaptive (0) | event-driven | 1.02% | **121 µs** | 149 µs | **yes** |
| `BPF_RB_NO_WAKEUP` | 50 ms | **0.18%** | 25.0 ms | 49.7 ms | no (p99 fails too) |
| `BPF_RB_NO_WAKEUP` | 10 ms | 0.47% | 5.1 ms | 10.1 ms | no |
| `BPF_RB_NO_WAKEUP` | 5 ms | 0.87% | 2.5 ms | 5.1 ms | no |
| `BPF_RB_NO_WAKEUP` | 2 ms | 1.72% | 1.04 ms | 2.1 ms | no, and over the CPU budget |

Suppressing wakeups is a 5.7× CPU win and it is **not available**: nothing on that
curve meets p50 < 1 ms. Adaptive wakeup is the only setting that does, and it fits.

### In-kernel rate limiting (performance-budget behaviors 1–3, 6)

Per-CPU token buckets, `network` 5,000/s, `process` 5,000/s, `dns` 2,000/s, each
divided by the 8 CPUs because the buckets are per-CPU:

| | Without limits | With limits |
|---|---|---|
| Generated | 500,016 | 500,016 |
| Captured | 500,017 | **45,497** (≈ 4,550/s against a 5,000/s target) |
| Dropped in kernel | 0 | **454,529** (counted per source) |
| BPF CPU per event | 1,141 ns | **487 ns** |
| Total BPF CPU | 0.5703 core-s | **0.2437 core-s** |

It works as specified and **more than halves** capture cost under flood, because a
dropped event never reaches the ring-buffer reserve. Drop counts are per-source and
readable, so behavior 6 (`system.status` metrics) is implementable as written.

Raw output: `logs/matrix-idle-normal.txt`, `logs/matrix-flood.txt` (8 A/B pairs),
`logs/matrix-nowakeup.txt`, `logs/matrix-drain.txt`, `logs/matrix-rate-curve.txt`,
`logs/bpf-stats.txt`, `logs/bpf-stats-exec.txt`. Every line is one `S2 {...}` JSON record.

## 3. What surprised me

1. **Per-event cost is 6.6× higher at low rates than under flood** — 7,475 ns at 200/s
   against 1,141 ns at 50,000/s, same probe, same machine. Cache warmth, not code. The
   consequence is practical: a per-event cost measured under flood **must not** be
   extrapolated to idle rates, and a budget stated without a rate is unfalsifiable.
2. **The BPF programs are not what costs money at desktop rates.** At 200 events/s the
   capture layer takes 1.02% of a core, of which the BPF programs are ~0.15%. The rest
   is per-event wakeup and ring draining in userspace.
3. **The cheapest large saving is blocked by a latency target, not by CPU.**
   `BPF_RB_NO_WAKEUP` cuts cost to 0.18%, and every drain interval that keeps p50 under
   1 ms costs as much as or more than just letting the kernel wake us.
4. **A/B subtraction is the wrong instrument at high rates.** With the load generator in
   the same process, flood-rate deltas ranged from −0.01 to 1.79 core-seconds across 8
   paired runs (median 0.62) because the generator's own 2–4 core-seconds swamps the
   signal. The kernel's `bpf_stats` counters gave 0.570 core-s directly, and the median
   of 8 A/B pairs agrees with it to within 9% — so the A/B was *accurate in aggregate*
   and *useless per run*. The CI benchmark should use `bpf_stats`.
5. **Rate limiting pays for itself twice** — it caps the event rate *and* it halves the
   per-event cost of the events it drops, since they never reach the ring buffer.
6. **Zero drops at 50k/s with a 4 MB ring buffer.** The ring never filled; the 10-second
   50k/s burst was absorbed entirely, and the queue drained in 652 ms.

## 4. Scope consequence

**The budget stands. Four spec changes, all in `03-agent/02-capture-core`:**

1. **`SECTION.md` must state the reference event rate** for "< 1.5% of one core average
   on normal desktop use". Per §3.1 the same code lands anywhere from 0.2% to over 2%
   depending on the rate. Recommend naming a sustained rate (this spike used 200
   events/s) and keeping the flood case as the separate ceiling it already is.
2. **`performance-budget` behavior 5 should name the instrument.** "A CI benchmark job
   records CPU, RSS and latency percentiles per source" — specify
   `kernel.bpf_stats_enabled` plus the process's own `utime+stime`, not wall-clock A/B,
   which §3.4 shows is unusable per run.
3. **Record that p50 < 1 ms forbids wakeup coalescing.** It is the binding constraint on
   capture CPU, and a future "make capture cheaper" task will reach for
   `BPF_RB_NO_WAKEUP` and find it blocked. If headroom is ever needed, relaxing p50 (to
   say 5 ms) buys a 2× CPU saving; that is a decision, not an implementation choice.
4. **State that the per-source limit is approximate.** Per-CPU buckets of `eps / ncpu`
   delivered ~4,550/s against a 5,000/s target (−9%) because load is not spread evenly
   across CPUs. Behavior 2's limits should be documented as ±10%, or the spec should
   accept a single shared bucket and the cache-line contention that comes with it.

**Not a spec change, but the honest caveats on this spike:**

- **"Normal desktop" here is synthetic:** 200 UDP sends/s, one `/bin/true` every 2 s and
  one loopback TCP connect every 2 s. It is not a replay of real desktop traffic and has
  no file or syscall sources. It is probably busier than an idle desktop and far lighter
  than a build.
- **The flood is UDP-only.** No other source reaches 50,000/s on this machine —
  fork/exec tops out around 2,450/s. A real flood would mix sources, and the per-source
  shedding order (behavior 3) is therefore **untested**: only one source was ever under
  pressure. That is the first thing to add if S2 is revisited.
- **Pi 4 (< 4%) is untested.** Cross-build and run as for S1.
- All numbers are from the S2 spike, which has no pipeline, no SQLCipher, no redaction
  and no rules engine. This bounds the capture layer only — S6 covers storage.

## 5. What it would take to turn a fail into a pass

It passed. The levers, in the order they should be reached for if a future measurement
fails, with the evidence for each:

1. **Turn on the in-kernel limits** (already specified): halves per-event cost and caps
   the rate. Biggest win, no latency cost.
2. **Relax p50** from < 1 ms to ~5 ms: enables `BPF_RB_NO_WAKEUP`, worth ~2× (1.02% →
   0.47% at 5–10 ms drain). Needs a decision, since it changes a user-visible promise
   about live display.
3. **Shed sources** per behavior 3 (file → syscall → dns → network → process). Untested
   here; test it before relying on it.
4. **Raise the budget** through a decision — last resort, and unnecessary on this
   hardware.

## How to reproduce

```
cd spikes/S2 && ./build.sh x86_64
sudo ./out/s2-x86_64 --phase flood  --rate 50000               # 10 s flood + 10 s recovery
sudo ./out/s2-x86_64 --phase flood  --rate 50000 --no-probes   # the A/B arm
sudo ./out/s2-x86_64 --phase normal --seconds 60 [--limits] [--no-wakeup] [--drain-ms N]
sudo ./measure-bpf-stats.sh 50000 [--limits]                   # exact per-program CPU
sudo ./measure-exec.sh                                         # process tracepoint cost
```

Each run prints one `S2 {...}` JSON line. `--no-probes` runs the identical workload
without loading the BPF, which is the other arm of every A/B above. Toolchain as S1
(nightly + `rust-src` + prebuilt `bpf-linker`).

**Ek reviews this before the results log in `10-discovery/FEASIBILITY-SPIKES.md` §3 is
filled in — that is a separate docs PR.** Spike code is never merged into product code.
