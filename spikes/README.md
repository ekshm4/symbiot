# Feasibility spikes — all testing phases in one place

**This branch (`spikes/all-phases`) is a convenience view.** It collects every
spike's code, logs and write-up into one tree so the whole testing phase can be
browsed without switching branches. The **real history is one branch per spike**
(`spikes/S1` … `spikes/S12`), where each spike was developed and committed with
its own message; this branch flattens them into a single commit.

Spike code is throwaway by design — `10-discovery/FEASIBILITY-SPIKES.md` §1 says
"what we keep is the answer, written in §3" — and none of it is merged into
`main`. It is kept here because the testing phases are worth being able to read.

The durable record is in the docs repo: each spike's `RESULT.md` is copied
verbatim to `symbiot-docs/10-discovery/results/spikes/`, the raw logs to
`.../logs/<spike>/`, and the graded summary table is §3 of
`FEASIBILITY-SPIKES.md`.

## What was tested, and what came out

**All twelve spikes have run.** Each is graded against **its own pass mark**
in `FEASIBILITY-SPIKES.md` §2, not against "it worked".

| | Question | Verdict | The finding that mattered |
|---|---|---|---|
| **S1** | Do the aya eBPF programs load on every D-015 platform? | **pass** (4 of 5; no Pi) | No verifier rejection on any kernel including 5.15 — the premise did not reproduce. `CAP_DAC_READ_SEARCH` is the load-bearing capability. Reproduced later on the committed harness (§6 of its RESULT). |
| **S2** | Can the capture layer stay inside its budget? | **partial** (laptop only) | Per-event cost varies **6.6×** with event rate, so a CPU budget with no stated rate cannot be checked. `p50 < 1 ms` is the binding constraint, not CPU. |
| **S3** | Can every connection be attributed to the right program? | **pass** | 166/166, 0 wrong. Attribution must be joined **in the kernel at connect time**; the cache must be primed from `/proc` or everything that exec'd before startup is unattributable. |
| **S4** | Can we block what users expect to block? | **pass** | `nft` applies a rule in **2 ms**. **Per-program blocking works** via `socket cgroupv2` and is inherited by forked and exec'd children. But a blocked connection **hangs** rather than failing fast. |
| **S5** | Can the App render the stream and Globe from the socket? | **partial** | **58.8 fps** with 500 endpoints and ~4,070 arcs, using 5–17% of the frame budget. Memory misses: 357 MB PSS against 300 MB, and **216 MB is the floor just to open a webview**. |
| **S6** | Can SQLCipher keep up with the pipeline? | **partial** | SQLCipher is **not** the obstacle; the ten mandated indexes are — without them the HDD sustains 4,754 ev/s at 0% shed, with them 584–1,514. The cipher alone is 1.6 core-%/1k ev/s against a whole-pipeline budget of 1. 5 GB of events is **5.5 hours**, not 30 days. **§6 re-measured destination cardinality**: it changes nothing on tmpfs, and the HDD varies **2.4× between identical runs**, so the headline 613 ev/s is one sample and not a figure. **§7 found the retention cap unimplementable as written**: `DELETE` returns **0%** of the disk, so a gigabyte cap needs `auto_vacuum=INCREMENTAL` at creation plus `incremental_vacuum` stepped to completion. |
| **S9** | Can isolation-forest scoring and training run on a Pi? | **partial** (no Pi) | Training is a non-issue (3.5 ms). **Scoring has only a 4.3× margin** against 50 µs — exactly what a Cortex-A72's 4–6× slowdown would erase. Quality is flat from 25 to 400 trees. |
| **S10** | Can we ship one-command installs? | **pass** | Protected in 8.9–51.5 s against a 120 s budget, no prompts, clean purge. Found a shipping bug: `symbiot status` can't read its own state dir as a normal user. |
| **S11** | Can route probing run without root abuse or long waits? | **pass** | **Needs no capability at all** — UDP + `IP_RECVERR` traced 20/20 with every capability dropped, closing a gap S1 left open. But the rate limit, not the probe, sets user-visible latency. |
| **S12** | Can an attacker with root silently blind the Agent? | **pass** | **Root cannot remove the probes** — `bpftool link detach` is refused on both kernels. Blinding it means stopping it, and that is recorded. Five limits for the trust docs. |

| **S7** | Is per-app TLS inspection workable on a desktop? | **pass** | Works for curl on system trust, **Firefox** from its own profile NSS db, and **pinned clients fail cleanly** (curl exit 90). HTTP/2 survives. **Chromium refuses the CA from the NSS user db** (`ERR_CERT_AUTHORITY_INVALID`) and **accepts it from a `CACertificates` managed policy** — verified with the NSS entry deleted and a control that removes the policy — so interception owns **three** trust paths, two of them system-wide. **HTTP/3 bypasses the design entirely** — QUIC never sends CONNECT — and **turning interception off is unmeasured**, now with three stores to clean. |

| **S8** | Is a local model good enough for the "Explain" sentence? | **partial** (a fail on the strict reading) | A 1B model writes a 5/5 sentence for one alert in 1.7 s and a useless one for the next. **Schema-valid is not good enough**: the constrained strategy was 4/4 valid while emitting `{"what":"it","why":"it","do":"it"}`. **The deterministic template beats both models at 0 ms.** The 0.5B invents threats. |

Nothing is unrun. What is still unanswered needs hardware or a decision, not
another spike — see below.

## Hardware that was never available

**No Raspberry Pi 4, so arm64 is untested across all twelve spikes**, and D-015
promises it. No 1–2 vCPU VPS either, and the reference laptop has a **5400 rpm
HDD**, so every S6 I/O figure is a floor. S9 is where this stops being a caveat
and becomes the answer: its one at-risk budget flips at exactly the slowdown a Pi
would bring, and `spikes/S9/build-aarch64.sh` builds the binary to settle it.

## Reproducibility

S1 and S10 were originally run with a guest harness that lived in a session
scratchpad and was never committed, so neither could be reproduced as its
write-up described. **Both have now been re-run against the committed harness**
(`spikes/S4/run-guest.sh`, shared into S7, S10, S11 and S12), and each records
the outcome in its own §6.

**Every verdict reproduced. Two timing figures did not** — S1's load+attach
varies 20–30% between runs, and S10's install→protected was recorded at 8.9 s
and measures 1.1 s. Both stay well inside their budgets, so no verdict changes.
The lesson is worth more than either number: **the verdicts here are robust and
the timings are not**, because the method was not written down precisely enough
to repeat. Where a number matters, the spec should say *how* it is measured —
the same defect S2, S6 and S9 each found in a different budget.

**S6 §6 and S7 then found it in write-ups of ours.** S6's headline throughput
figure turned out to be one sample from a distribution with a 2.4× spread — the
same configuration measured 1,502 and 619 ev/s — so a number that had been
quoted precisely could only ever support "it sheds heavily". Its per-request and leaf-keygen
figures were quoted from a run whose log a later arm overwrote, and the same
script on the same image measured them 34–55% apart (§2.6 of its RESULT). The
ratios held; the absolute numbers never should have been stated as precise.

## Running any of them

Each spike directory has its own `README.md` and a "How to reproduce" section in
its `RESULT.md`. The ones needing root run in a throwaway guest via the committed
harness (`spikes/S4/run-guest.sh`, copied into S11 and S12) — a qcow2 overlay per
run, an `xorriso` NoCloud seed, **no root on the host**.
