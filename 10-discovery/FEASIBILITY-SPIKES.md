# Feasibility Spikes

**Status:** Draft v0 · 2026-10-01 · these are the only build work allowed
before the scope freeze (D-061).

A spike is a small, time-boxed experiment that answers one question: **can
we build this, with the time and skills we have?** It's not product code.
Spike code lives in a `spikes/` repo or branch and is thrown away. What we
keep is the answer, written in §3.

Cagan (*Inspired*, ch. 21) puts this check next to the usability and value
checks, and before any spec is handed over. Spikes run **in parallel** with
the charter interviews. The engineer is the founder, so we keep it small:
about 1–3 days per spike.

## 1. Rules

- Each spike has one question, a method, a pass mark, a time box and an
  owner.
- When the time box ends, write down what we know, even if it's "unknown".
  Never extend silently.
- A failed spike is a good result. It changes scope before money and time
  are spent. Record the scope consequence.
- Measure on the **real target hardware**:
  - an ordinary or older x86_64 laptop, e.g. Ek's own Ubuntu laptop, as
    the low-end reference
  - a Raspberry Pi 4 on aarch64
  - a small VPS with 1–2 vCPU
- Numbers are judged against the budgets already in the specs. These
  spikes don't invent new budgets.

## 2. The spikes, in priority order

Priority is risk × how much v1 depends on the answer.

| # | Question | Why it's risky | Method | Pass mark | Time box | If it fails |
|---|----------|----------------|--------|-----------|----------|-------------|
| **S1** | Do aya eBPF programs (process exec/exit, TCP/UDP connect, DNS) load and pass the verifier on every D-015 platform? | Little Snitch for Linux reports verifier limits below kernel 6.12. D-015 promises 5.15+. | A minimal aya loader with the 3 probe types. Run on Ubuntu 22.04 (5.15), Ubuntu 24.04, Debian 12 (6.1), Fedora current, and Pi 4 (Ubuntu Server arm64 and Raspberry Pi OS). Check that BTF is present. | Loads and emits events on ≥ 4 of 5. Any failure has a known fix. | 3 days | Raise the kernel floor in D-015, and/or drop Raspberry Pi OS and recommend Ubuntu on the Pi. |
| **S2** | Can the capture layer stay inside its budget? | `03-agent/02-capture-core/SECTION.md`: < 1.5% of one core, < 40 MB RSS, p99 < 20 ms; Pi 4 < 4% | The S1 loader + ring buffer + `flood` fixture load (50k/s for 10 s) + a normal desktop day | Within budget on laptop and Pi; recovers within 5 s after the flood | 2 days | Cut default sources (syscall off), lower rate limits, or change the budget through a decision. |
| **S3** | Can we attribute every connection to the right program, including short-lived processes, containers and namespaces? | The Globe, per-program list and process rollup are only as good as this | Run `process_rollup`-style workloads: `curl` in a loop, a Docker container, a Flatpak app, a process that exits immediately | ≥ 99% of connections attributed with pid, exe and container id; no wrong attributions | 2 days | Show "unknown program" instead of guessing. Raise it as the top v1 technical risk. |
| **S4** | Can we block what users expect to block? | `response.block_ip` blocks addresses. Users may expect "block **this app**", as Little Snitch does. | nftables set blocking by IP and by domain; check whether a per-program block is practical (cgroup v2 socket matching) | IP/domain block applies in < 1 s and can be undone. The per-program answer is written down. | 2 days | Keep IP/domain blocking for v1 and test in interviews whether per-app blocking is a must (H4 tasks). |
| **S5** | Can the Tauri App render the live stream and the Globe smoothly from the Unix socket? | Rendering 1,000 events/s on an older laptop | Tauri v2 shell + `agent-client` over JSON-RPC + virtualized list + Globe with the `globe_session` and `destinations_mix` fixtures | 60 fps idle, ≥ 30 fps under 1k events/s, App RSS < 300 MB | 3 days | Batch and aggregate in the backend; lower Globe detail; reduced-motion as default on weak GPUs. |
| **S6** | Can SQLCipher keep up with the pipeline? | Encrypted writes at 5,000 events/s, plus queries for the UI | `encrypted-storage` prototype; batch inserts; WAL; measure the pipeline budget (p99 < 100 ms end to end) | Budget met; storage growth per day measured and written down | 2 days | Batch harder, store less by default (`storage-and-retention`), aggregate network events. |
| **S7** | Is per-app TLS inspection workable on a normal desktop? | CA trust stores (system, NSS for Firefox and Chrome), certificate pinning, HTTP/2 and HTTP/3 | Local proxy + generated CA; try Firefox, Chrome, `curl`, a pinned app | Works for browsers and `curl`; pinned apps fail **visibly**, not silently | 3 days | Move deep inspection after v1 (it's already opt-in, D-028). The Globe and metadata are still v1. |
| **S8** | Is a local model good enough for the "Explain" sentence, and can the model adapter (D-068) drive a 1B model (for example dolphin-1b-16k via Ollama on the reference laptop) through its constrained, prompted and none strategies? | Plain language is the core promise. A cloud model is opt-in only (P1). | Run the `sysupd_exfil` and `ssh_bruteforce` alerts through 2–3 small local models (e.g. through Ollama) and one cloud model. Rate correctness and plainness 1–5. | A local model scores ≥ 4/5 on both, in < 10 s on the reference laptop | 2 days | Template-based explanations for the top 20 alert types, with the LLM as an extra. AI stays optional (D-013). |
| **S9** | Can isolation-forest scoring and training run on a Pi? | `11-ml-engine` budget: scoring < 50 µs; training < 4 min on a Pi 4 | Train on `labeling_gate` (1,240 events) and score `sysupd_exfil` | Within budget; the fixture event scores below −0.50 | 1 day | Train only on laptop or desktop Agents, and copy models to the Pi. |
| **S10** | Can we ship one-command installs? | Cagan ch. 38: installation must be close to bulletproof | Build `.deb` + `.rpm` + systemd unit for `symbiotd`, and a Tauri `.deb`/AppImage. Install on clean VMs. | Clean install → protected in < 2 min with no prompts beyond sudo; clean uninstall | 3 days | Start with Ubuntu/Debian only. Document Fedora as manual. |
| **S11** | Can route probing (D-045) run without root abuse or long waits? | Opt-in active probing; rate limits; ICMP filtering | traceroute-style probes from the Agent to 20 destinations | p95 < 10 s per destination, rate-limited, clean audit entries | 1 day | Drop the hop chain from the 60-second demo, and keep D-045 Proposed. |
| **S12** | Can an attacker with root silently blind the Agent? | Every host agent has this limit. We must be able to state ours plainly. | Unload a probe, kill the daemon, edit the config (`self_tamper` fixture) | Each one leaves a visible trace (health strip, `unclean_stop`) | 1 day | Document the limit in `trust/SECURITY-OVERVIEW.md`. This is never a launch blocker by itself. |

**Total time box:** about 25 working days. **NEEDS EK:** weekly hours. With
about 10 hours a week this runs alongside the 6–8 week discovery window
only if S1–S6 come first and S7–S12 are done or deferred by week 8.

## 3. Results log

Fill in one row per spike when its time box ends. Link the raw numbers
(CSV, screenshots) under `10-discovery/results/spikes/`.

| # | Date | Result (pass / fail / partial) | Key numbers | Scope consequence | Decision touched |
|---|------|-------------------------------|-------------|-------------------|------------------|
| S1 | | | | | D-015 |
| S2 | | | | | — |
| S3 | | | | | — |
| S4 | | | | | — |
| S5 | | | | | D-003 |
| S6 | | | | | — |
| S7 | | | | | D-028 |
| S8 | | | | | D-013, D-022 |
| S9 | | | | | — |
| S10 | | | | | — |
| S11 | | | | | D-045 |
| S12 | | | | | — |

## 4. Who builds spikes

Ek or a build agent. Spikes are good work for a coding agent: give it the
row above, the relevant spec, and the fixture. The Ops Agent's T1 task
(`90-operations/OPS-AGENT.md`) can run spikes, but it only opens a branch
and a write-up. It never merges.
