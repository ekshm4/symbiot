# S11 — Can route probing run without root abuse or long waits?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S11 · **Decision touched:** D-045
**Run:** 2026-10-03 · **Time box:** 1 day · **Used:** about two hours
**Pass mark:** p95 < 10 s per destination, rate-limited, clean audit entries

## 1. Answer

**PASS** — 6 of 6 checks on both kernels. And the headline answers a question
left open by another spike:

- **Route probing needs no capability at all.** With **every capability dropped
  from the bounding set** and running as an unprivileged user, UDP probes with
  `IP_RECVERR` traced **20 of 20 destinations**, with results identical to root.
  **This closes the gap S1 flagged** — S1 recorded that the keep-set in
  `process-and-privileges` behaviour 3 lacks `CAP_NET_RAW` while
  `hop-path-routes` needs to send TTL-stepped probes, and called it "a real gap
  [that] still needs a decision". For the spec's **default** method, `udp`, there
  is no gap: nothing needs adding to the keep-set.
- **Raw sockets are correctly refused** without `CAP_NET_RAW` (`EPERM`), on both
  kernels. So the gap would be real if anyone implemented this with raw sockets.
  The spec already says UDP; it is worth saying *why*.
- **No long waits.** p95 per destination is **0.30 s** on 6.1 and **0.61 s** on
  5.15 — 16× to 33× inside the 10 s mark.
- **The rate limit is enforced** and **every probe leaves a clean audit entry**
  (100% valid, `action: routes.probe`, labelled `symbiot_self`).

**But the pass mark measures the wrong thing, and at the spec's own defaults the
answer is much tighter than 0.3 s suggests** — §1.1.

**One portability finding that changes a spec option:** `routes.method = icmp` is
**not available by default on Debian 12**. `net.ipv4.ping_group_range` is `1 0`
(an empty range) there, so an ICMP datagram socket is refused with `EACCES`
**even to root**; on Ubuntu 22.04 the range is `0 2147483647` and it is allowed to
everyone. The spec offers `icmp` as a simple alternative to `udp`; on half the
tested platforms it needs `CAP_NET_RAW` or a sysctl the Agent has no business
changing (§4.2).

### 1.1 The pass mark measures the probe, not the wait

`routes.max_probes_per_min` defaults to **6** — one probe every 10 seconds. So:

- the **probe** takes 0.3–0.6 s, which is what "p95 < 10 s per destination"
  measures, and it passes easily
- the **destination** waits up to 10 s for its slot, which puts the real
  per-destination latency **exactly at the 10 s mark**, not comfortably inside it
- mapping a day's destinations is set by the rate limit alone: the
  `destinations_mix` fixture has **300 destinations**, which at 6/min is
  **50 minutes**. The 20 destinations this spike probed took **19.3 s** at 60/min
  and would take **3 minutes 10 s** at the default 6/min.

So the honest statement is: probing is fast and cheap; **filling the Globe's hop
chains is slow by design**, and a user will see most destinations without a hop
chain for the first hour. That is a product consequence of a config default, not
a feasibility problem, and the Globe design asked for hop chains (§4.3).

## 2. Numbers

Both guests are qcow2 overlays on cached cloud images via `run-guest.sh`, **no
root on the host**. The §1 rules forbid third-party hosts, so the topology is
built inside the guest from network namespaces — a linear chain of five routers
with four destination addresses on each, giving **20 targets at hop depths 1 to
5**. `r3` drops its own outbound ICMP `time-exceeded`, so every route through it
has a genuine silent hop.

```
root ns --- r1 --- r2 --- r3 --- r4 --- r5
             |      |      |      |      |
           4 dsts   4      4      4      4        (20 targets, depths 1-5)
                        drops ICMP time-exceeded
```

Verified end to end: mean hop count across the 20 targets is **3.0**, which is
exactly the mean of depths 1–5, and the deepest route reads

```
10.95.0.1 → ["10.11.0.2", "10.11.2.2", "*", "10.11.4.2", "10.95.0.1"]
```

— five hops with the `*` at r3, which is `hop-path-routes` behaviour 4's silent
hop working.

### 2.1 The capability matrix

`unpriv` is an unprivileged uid with `setpriv --inh-caps=-all --bounding-set=-all`,
i.e. no capability is even obtainable. Raw rows in `logs/matrix-s11.jsonl`.

| kernel | run | mode | ok / 20 | p95 | silent hops | error |
|---|---|---|---:|---:|---:|---|
| 6.1 | **unpriv** | **udp-recverr** | **20/20** | **0.303 s** | 8 | — |
| 6.1 | unpriv | icmp-dgram | 0/20 | — | — | `socket: 13 Permission denied` |
| 6.1 | unpriv | raw | 0/20 | — | — | `socket: 1 Operation not permitted` |
| 6.1 | root | udp-recverr | 20/20 | 0.303 s | 8 | — |
| 6.1 | root | icmp-dgram | **0/20** | — | — | `socket: 13 Permission denied` **even as root** |
| 6.1 | root | raw | 20/20 | 0.301 s | 8 | — |
| 5.15 | **unpriv** | **udp-recverr** | **20/20** | **0.606 s** | 12 | — |
| 5.15 | unpriv | icmp-dgram | 4/20 | 0.0001 s | 0 | `recv: 113 No route to host` |
| 5.15 | unpriv | raw | 0/20 | — | — | `socket: 1 Operation not permitted` |
| 5.15 | root | udp-recverr | 20/20 | 0.606 s | 12 | — |
| 5.15 | root | raw | 20/20 | 0.602 s | 12 | — |

`net.ipv4.ping_group_range`: **`1 0`** on Debian 12 (empty — nobody may open a
ping socket), **`0 2147483647`** on Ubuntu 22.04 (everybody may).

The unprivileged UDP row is **identical to the root row** on both kernels, which
is the whole point.

### 2.2 Where the time goes

p95 tracks silent hops, not distance: 8 silent hops on 6.1 → 0.303 s; 12 on 5.15
→ 0.606 s, which is two timeouts rather than one. **Each silent hop costs a full
probe timeout** (300 ms here), so the per-destination worst case is
`silent_hops × timeout`, and that is the number to budget rather than hop count.
A real internet path with several non-responding hops and a realistic 1–2 s
timeout would be several seconds — still inside 10 s, but not by the margin these
numbers suggest (§4.4).

### 2.3 The rate limit and the audit trail

| | |
|---|---|
| 20 probes at `max_probes_per_min = 60` | **19.3 s** (6.1) / 19.6 s (5.15) — at least 19 enforced intervals |
| audit entries | **100** (6.1) / 140 (5.15), **0 malformed** |
| every entry has | `action: routes.probe`, the target, mode, hop count, elapsed, and the `symbiot_self` label behaviour 3 requires |

## 3. What surprised me

1. **The CAP_NET_RAW gap does not exist for the specced method.** I expected to
   confirm S1's open gap and instead closed it. An unconnected-capability UDP
   socket reading its own ICMP errors is all route probing needs, and that is
   what `traceroute -U` has always done.
2. **Debian refuses ICMP ping sockets to root.** `ping_group_range` of `1 0` is an
   empty range, and root's gid 0 is not inside it — so `EACCES` for uid 0. Root
   has to fall back to `SOCK_RAW` (hence `CAP_NET_RAW`). I expected the
   capability story to be "unprivileged or root"; it is "which socket type", and
   the distro decides.
3. **Two of my own bugs made every hop look silent**, and both survived a run:
   - an unconnected UDP socket does not get ICMP errors matched to it, so
     `connect()` before `send()` is required, and
   - `sockaddr_in.sin_family` is **host** byte order while `sin_port` is network
     order. Unpacking both big-endian read `AF_INET` as 512 and silently
     discarded every router address. The raw-socket mode resolved the same hops
     correctly the whole time, which is what finally pointed at the parser rather
     than the network.
4. **The rate limit, not the probe, is the user-visible latency** (§1.1). I set
   out to measure probe speed and the interesting number turned out to be a
   config default.

## 4. Scope consequence

### 4.1 `process-and-privileges` behaviour 3 — close S1's open gap, and say why

S1 left "route probes need `CAP_NET_RAW`, which the keep-set does not contain" as
a real gap needing a decision. Measured: **it does not, for `routes.method = udp`**
— the default. Add a line to the keep-set note saying route probing uses a UDP
socket with `IP_RECVERR` and therefore needs **no** capability, and that this is
*why* UDP is the default rather than an arbitrary choice. Without that sentence
somebody will reimplement it with `SOCK_RAW` and quietly reintroduce
`CAP_NET_RAW` into the keep-set.

### 4.2 `hop-path-routes` behaviour 3 and config — `routes.method = icmp` is not portable

The config offers `udp | icmp` as if they were equivalent. They are not:

- on **Debian 12**, `ping_group_range` is empty, so an ICMP datagram socket is
  refused **to every uid including root**; `icmp` mode would need `CAP_NET_RAW`
  (a raw socket) or a sysctl change
- on **Ubuntu 22.04** it is wide open and `icmp` works unprivileged
- the Agent must not change `net.ipv4.ping_group_range` — that is a
  system-wide security setting and touching it would contradict the modest
  footprint the trust docs promise

Recommend one of: **drop the `icmp` option for v1** (UDP works everywhere and is
already the default); or keep it and specify that selecting it may require
`CAP_NET_RAW`, which changes the keep-set and therefore needs a decision. **My
recommendation is to drop it** — it buys nothing measured here and costs a
capability on half the platforms tested.

### 4.3 The Globe will show most destinations without a hop chain for the first hour

At `max_probes_per_min = 6`, 300 destinations (the `destinations_mix` fixture's
count) take **50 minutes** to map. This is correct behaviour — the limit exists so
probing is unobtrusive — but it is a user-visible consequence nothing states:

- `globe-panels` should show "route not measured yet" distinctly from "no route",
  because the first is temporary and the second is not. Behaviour 4 stores
  silent hops as `*` but says nothing about the *not yet probed* state.
- the plain-language layer should say hop chains appear gradually.
- worth asking in the H4 usability tasks whether a half-filled Globe reads as
  broken.

This is also the honest answer to the row's fallback ("drop the hop chain from
the 60-second demo"): **the hop chain cannot be in a 60-second demo at the default
rate** — six destinations at most. Either the demo enables a higher rate
explicitly and says so, or it shows pre-measured fixture routes, or it drops the
hop chain. The fixture `route_hops` exists for exactly this.

### 4.4 Budget the timeout, not the hop count

Per-destination worst case is `silent_hops × probe_timeout` (§2.2), and a real
path has more silent hops than this topology. `hop-path-routes` has no timeout
key; add one (`routes.probe_timeout_ms`) and state the worst case as
`max_ttl × timeout` so the 10 s mark can be checked against a configuration
rather than hoped for. At 30 hops and a 1 s timeout the worst case is 30 s, which
**exceeds the pass mark** — so either the timeout or `max_ttl` has to be bounded
deliberately.

### 4.5 D-045's privacy review is still the open item, and this spike does not touch it

D-045 is Accepted "(the privacy review is still to be done before route probing
ships)". S11 answers the engineering question only. Nothing here measured
behaviour 1 (default off), behaviour 6 (skip while the Kill Switch is engaged,
capture is paused, or the connection is metered) or behaviour 7 (the human-only
switch and the "ROUTE PROBES ON" badge) — and those are the behaviours the privacy
argument rests on. **The spike passing is not evidence that D-045 is safe to
ship.**

### 4.6 Honest limits of this spike

- **Synthetic topology.** Namespace veth links have sub-millisecond latency, no
  loss, no asymmetric routing, no MPLS, no ICMP rate limiting by intermediate
  operators, and no firewalls dropping UDP to high ports — which is the single
  most common real-world cause of a failed traceroute. **Real paths will be
  slower and have more silent hops than anything here**, and that is the number
  §4.4 says to budget.
- **The ICMP mode's multi-hop behaviour is unmeasured.** My `icmp-dgram`
  implementation resolved only the 4 direct targets (`EHOSTUNREACH` beyond the
  first hop), so the 4/20 in §2.1 is a limitation of the spike's prober, **not
  evidence that ICMP mode fails for multi-hop**. The availability finding (§4.2)
  is solid because it is about socket creation; the throughput finding is not.
- **The prober is Python, the Agent is Rust.** Socket semantics and capabilities
  are identical, so the capability result transfers; the per-probe overhead does
  not, and Python's is the larger.
- **No IPv6.** `hop-path-routes` says nothing about it either, which is itself
  worth noticing.
- **No GeoIP/ASN mapping** (behaviour 4's country chain), no `unusual` route
  detection (behaviour 5), no refresh-after-`refresh_days` logic (behaviour 2),
  and no interaction with the known-destinations cache.
- **Two kernels, x86_64 only, in a VM** — same gap as every other spike.
- The default-off promise (behaviour 1) is untestable here: there is no config
  plumbing in the spike. It is one line in the real daemon, but it is the
  behaviour the entire privacy case for D-045 rests on.

## 5. What it would take to turn a fail into a pass

It passes. The work is specification: close S1's capability gap with a sentence
(§4.1), decide whether `routes.method = icmp` survives v1 (§4.2), add a probe
timeout and state the worst case against the 10 s mark (§4.4), and tell the Globe
how to show "not measured yet" (§4.3). The measurement worth adding before any of
it is trusted is **one real internet path**, because firewalls dropping UDP to
high ports are the normal case and a namespace chain cannot show that.

## How to reproduce

```sh
cd spikes/S11
./run-guest.sh guest/s11.sh debian-12   2048 "guest/probe.py:/usr/local/bin/probe.py"
./run-guest.sh guest/s11.sh ubuntu-2204 2048 "guest/probe.py:/usr/local/bin/probe.py"

# one mode by hand, inside the guest, after the topology is built:
python3 /usr/local/bin/probe.py --mode udp-recverr --targets 10.95.0.1 --json
```

`run-guest.sh` is the S4/S12 harness. **No root on the host**: a qcow2 overlay per
run, an `xorriso` NoCloud seed, and the guest builds the namespace topology and
runs the probes as root and as an unprivileged user. Each run prints `S11_CHECK`
lines, one `S11_PROBE` per mode and run, the `S11_ROUTE` detail, and one
`S11_SUMMARY`; full serial logs land in `logs/`.
