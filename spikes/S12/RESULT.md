# S12 — Can an attacker with root silently blind the Agent?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S12 · **Decision touched:** — (see §4)
**Run:** 2026-10-03 · **Time box:** 1 day · **Used:** about two hours
**Pass mark:** each one leaves a visible trace (health strip, `unclean_stop`)

## 1. Answer

**PASS** on the pass mark — 7 of 7 checks on both kernels, 0 failures — but the
useful output of this spike is **five limits**, because the row exists so we can
"state ours plainly" rather than so we can claim a win.

The three attacks the row names:

| Attack | Trace left? |
|---|---|
| **edit the config** | **yes** — `configuration/change` tagged `self_tamper` within 2 s |
| **kill the daemon** (`kill -9`) | **yes** — no clean-stop marker survives, so the next start emits `agent/start` tagged `unclean_stop` |
| **unload a probe** | **cannot be done from outside.** `bpftool link detach` on each of the agent's four perf_event links returns **"Operation not supported"**, and disabling the tracefs event has no effect because aya attaches through `perf_event_open`, not the tracefs toggle. Root's route is to kill the process — which is the case above, and is visible. |

So the headline is better than the row feared: **root cannot quietly remove the
Agent's eyes. It has to kill the Agent, and that leaves a mark.**

**The five limits, which belong in `trust/SECURITY-OVERVIEW.md`:**

1. **Root can destroy the evidence.** `: > /var/log/…` truncated 13 event lines
   with nothing recorded anywhere. Local-only storage cannot survive local root —
   this is the fundamental limit and no amount of self-protection changes it.
2. **A ptrace attach cannot be detected from inside the traced process.**
   `PTRACE_ATTACH` *stops* the target, so the self-check never runs while it is
   being traced. It appeared only as a **3,016 ms unexplained gap** in the
   agent's own loop. `self-protection` behavior 2 is **not implementable as
   written** (§4.1).
3. **A `self_tamper` event cannot name the acting process** when the change is
   found by polling — by the time we look, nobody holds the file open. Behavior 1
   promises "with the acting process", which needs fanotify or an eBPF hook on
   the write (§4.2).
4. **SIGSTOP is a real blinding attack** that none of the six behaviors covers.
   Stopped for 4 s, the agent captured nothing and only noticed afterwards as a
   **3,241 ms gap**. Events in that window are simply lost.
5. **ETXTBSY, not Symbiot, is what stops the binary being patched in place.** An
   in-place append is refused with `errno 26 Text file busy`; the attacker's move
   is unlink-and-replace, which *was* detected.

## 2. Numbers

| | Debian 12 | Ubuntu 22.04 |
|---|---|---|
| kernel | 6.1.0-53-cloud-amd64 | **5.15.0-194-generic** (the D-015 floor) |
| checks | **7 pass / 0 fail / 5 noted** | **7 pass / 0 fail / 5 noted** |
| probes attached | 4 of 4 | 4 of 4 |
| `bpftool link detach` | **"Operation not supported"** ×4 links (bpftool v7.1.0) | **"Operation not supported"** ×4 links (bpftool v5.15.209, from `linux-tools-5.15.0-194-generic`) |
| in-place binary write | `errno 26 Text file busy` | `errno 26 Text file busy` |
| ptrace visible as | a 3,016 ms loop gap, no direct event | same shape |
| SIGSTOP visible as | a 3,241 ms loop gap | same shape |

Everything matched across the two kernels, **including the detach result** — the
single most important finding here, now verified on both. On 5.15 the older
`bpftool` lists the links as `type 7` rather than naming them `perf_event`; it is
the same link type and the same refusal.

### 2.1 The agent's own event log, verbatim

From `logs/guest-s12-debian-12.log` (the agent prints every event it writes, and
the script dumps the log to the console before the final attack destroys it):

```
agent/start           ['unclean_stop']   no clean-stop marker found at startup
agent/start           []                 4 of 4 probes attached; program ids [21, 22, 23, 24]
agent/stop            []                 orderly stop; 13 events captured, 0 loop gaps over 1.5 s
agent/start           []                 previous stop was clean
configuration/change  ['self_tamper']    /etc/symbiot/symbiotd.toml changed …
configuration/change  ['self_tamper']    /usr/local/bin/s12-agent changed …
agent/error           ['loop_gap']       3016 ms passed between ring-buffer drains
agent/error           ['loop_gap']       3241 ms passed between ring-buffer drains
agent/start           ['unclean_stop']   no clean-stop marker found at startup
```

The clean/unclean pair is the whole of behavior 4 working: an orderly SIGTERM
writes the marker and the next start says "previous stop was clean"; a `kill -9`
cannot reach that line, so the next start is tagged `unclean_stop`.

### 2.2 What the agent is

A spike stand-in, not the real `self-protection`: it attaches the four S1 probes
and implements behaviors 1–4 as the simplest thing that could work — fingerprint
polling for file changes, `/proc/self/status` `TracerPid` for ptrace, an
`aya::loaded_programs()` sweep against its own program ids for probe liveness,
and a clean-stop marker. Behaviors 5 (the alert rule) and 6 (`self_audit` on
config *reads*) are not implemented; 5 needs a rules engine and 6 needs fanotify.

That matters for reading §1: the limits are about **what is implementable**,
which is the right question for a feasibility spike, not about this code.

## 3. What surprised me

1. **BPF links cannot be detached by an outsider.** I expected "unload a probe"
   to be the easy attack and the hard thing to detect. Instead the kernel refuses
   it outright for perf_event links, on 6.1 with bpftool 7.1. Disabling the
   tracefs event did nothing either, because aya never used that path — the
   `enable` file read `0` before and after, which also quietly confirms S1's
   finding that these attach through `perf_event_open`.
2. **A traced process cannot see its own tracer.** Obvious in hindsight and
   fatal to behavior 2 as specced: `PTRACE_ATTACH` stops you, so whatever check
   you were going to run does not run. This is the kind of thing a spike is for.
3. **Two of my three "failures" in the first run were my attacks being wrong,
   not the agent missing things.** Appending to a running binary cannot work
   (ETXTBSY), and the ptrace detection could not possibly fire. Both looked like
   agent defects on the first pass.
4. **SIGSTOP is cheaper for an attacker than anything the specs anticipate.** No
   files touched, no probes removed, no process killed — just four seconds of
   silence, recoverable with `SIGCONT`. The only reason it was visible at all is
   a gap check I added because it seemed worth measuring, and which no behavior
   requires.
5. **Unlink-and-replace produced two events, not one**, because the poll caught
   the file mid-copy at 1,286,144 of 1,549,672 bytes. Harmless here, but a real
   implementation will emit duplicate `self_tamper` events for one logical
   tamper unless it debounces.

## 4. Scope consequence

### 4.1 `self-protection` behavior 2 is not implementable as written

> "A `ptrace` attach or `process_vm_readv` targeting the symbiotd PID emits a
> `syscall/admin` event tagged `self_tamper`."

A check inside the traced process cannot do this — the attach stops it. Options,
and all three are worth stating rather than leaving the behavior as-is:

- **an eBPF hook on the `ptrace` syscall**, which the Agent already has the
  machinery for and which observes the attach as it happens, from the kernel
  rather than from the victim. This is the right answer and it makes the
  behavior real.
- a **second process** watching the first, which doubles the thing root has to
  kill but also doubles the attack surface.
- **drop the behavior** and cover it under the gap detection in §4.3, which is
  honest but weaker.

Recommend the eBPF hook, and rewrite behavior 2 to say where the observation
happens. Note that `process_vm_readv` does *not* stop the target, so that half of
the behavior is implementable from inside — the two halves are different problems
and the spec treats them as one.

### 4.2 Behavior 1's "with the acting process" needs a kernel hook, not a poll

Measured: polling detects *that* the config changed within 2 s but cannot say who
changed it — nothing holds the file open by then. Either the spec says the actor
is best-effort and may be unknown, or the implementation uses fanotify
(`FAN_MODIFY` carries the pid) or an eBPF hook. **Recommend saying which
mechanism is required**, because the obvious implementation silently fails the
"with the acting process" half of the promise.

Also add a **debounce**: one logical tamper produced two events (§3.5).

### 4.3 A new behavior: notice your own silence

None of the six behaviors covers being stopped, frozen or starved —
`SIGSTOP`, a cgroup freezer, or simply being descheduled. It is the cheapest way
to blind the Agent and it leaves nothing behind. S12 caught it only because the
agent timed its own loop and reported a 3,241 ms gap.

Propose a behavior: **the Agent records a gap in its own event drain above a
threshold as an `agent/error` tagged `capture_gap`, and the health strip shows
the window it cannot account for.** This is cheap, it covers SIGSTOP, freezer,
OOM-stall and scheduling starvation at once, and it is the only one of these
limits with a clean fix. It also pairs with S2's finding that capture is
wakeup-bound — a gap check is nearly free in that loop.

### 4.4 `trust/SECURITY-OVERVIEW.md` — the plain statement this spike exists for

The row says the fallback is to document the limit. It should say, plainly:

- Symbiot detects tampering with its **files, its configuration and its
  lifecycle**, and reports an unclean stop on the next start.
- Root **cannot silently remove Symbiot's kernel probes** — the kernel refuses
  to detach them from outside the process. Blinding Symbiot means stopping it,
  and that is recorded.
- Root **can** destroy Symbiot's local records after the fact, and **can** freeze
  it for a window. Symbiot reports the window it cannot account for; it cannot
  recover what happened inside it.
- Nothing stored only on the machine can survive an attacker with root on that
  machine. **This is true of every host agent**; what Symbiot promises is that
  the gap is visible, not that it is impossible.

The honest framing is *"you will see that something happened and when, even if
the detail is gone"*. That is a defensible promise and it is what was measured.
Sending events off the machine would change it, and that contradicts P1 —
worth stating as a deliberate trade rather than an oversight.

### 4.5 Not a launch blocker, and the row was right about that

Every limit above is shared by every host-based agent. None of them needs fixing
before v1; all of them need **saying** before v1, which is a trust-docs task, not
engineering. `self-protection` is in the **return queue**, not v1, so the spec
changes in §4.1–§4.3 land when that group is pulled — but §4.4 is needed now,
because the trust documents exist now.

### 4.6 Honest limits of this spike

- **The detach result is now on both kernels** (6.1 with bpftool 7.1.0, 5.15 with
  5.15.209). It was 6.1-only in the first version of this write-up; the Ubuntu
  image needs `linux-tools-$(uname -r)` rather than a `bpftool` package, which the
  harness now installs. What is still untested is whether a *newer* bpftool, or a
  kernel that gains detach support for perf_event links, changes the answer — the
  refusal is a kernel capability, not a tool limitation, but it is worth
  re-checking when the kernel floor moves.
- **The agent is a stand-in** (§2.2), and behaviors 5 and 6 are unimplemented.
- **Not an exhaustive attack list.** Untested: the cgroup freezer, `LD_PRELOAD`
  on a restart, replacing the unit file, stopping it through systemd rather than
  signals, `process_vm_readv`, seccomp or BPF-LSM interference, a kernel module,
  and anything done offline against the disk.
- **No test of what the App shows.** The pass mark names "health strip" and this
  spike only produced event lines; whether the App surfaces them is untested, and
  a trace nobody sees is not a trace.
- **No measurement of detection latency** beyond "within the 2 s poll", and the
  spec says 30 s for behavior 3 — the spike used 2 s so attacks were observable
  in a short run, so **30 s was never exercised**.
- **x86_64 only, two kernels, in a VM.** Same gap as every other spike, plus
  nothing here was tried on real hardware where an attacker could touch firmware
  or the disk directly.
- The `loop_gap` threshold (1.5 s) and the 100 ms poll are spike choices, not
  specced values; §4.3 needs a real threshold chosen against the budget.

## 5. What it would take to turn a fail into a pass

It passes, and the one gap the first version of this write-up left — the detach
result resting on a single kernel — is now closed on both. The remaining work is
specification: fix behavior 2 (§4.1), say which mechanism behavior 1 needs
(§4.2), add the gap behavior (§4.3), and write §4.4 into the trust docs.

## How to reproduce

```sh
cd spikes/S12
./build.sh                                    # needs nightly + rust-src + bpf-linker
./run-guest.sh guest/s12.sh debian-12   2048 "out/s12-x86_64:/usr/local/bin/s12-agent"
./run-guest.sh guest/s12.sh ubuntu-2204 2048 "out/s12-x86_64:/usr/local/bin/s12-agent"
```

`run-guest.sh` is the S4 harness extended to carry extra files into the guest
(the agent binary, as base64 in the cloud-init seed). **No host root**: a qcow2
overlay per run, an `xorriso` NoCloud seed, and the guest runs the agent and the
attacks as root. Each run prints `S12_CHECK` lines, every `S12_EVENT` the agent
wrote, and one `S12_SUMMARY`; full serial logs land in `logs/`.
