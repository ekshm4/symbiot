# S4 — Can we block what users expect to block?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S4 · **Decision touched:** — (see §4.1)
**Run:** 2026-10-03 · **Time box:** 2 days · **Used:** about two hours
**Pass mark:** IP/domain block applies in < 1 s and can be undone. The per-program answer is written down.

## 1. Answer

**PASS**, on both kernels tested, 7 of 7 checks each. And the answer to the
question behind the row — *can users block an app, the way Little Snitch
does?* — is **yes**.

- **A rule is live when `nft` returns, and `nft` returns in 2 ms.** Not 1 s —
  three orders of magnitude inside the mark. Undo is 13–27 ms.
- **Per-program blocking works.** `socket cgroupv2 level 1 "<name>"` blocked
  only the program inside the cgroup (12 blocked attempts) while a second
  program outside it kept connecting (20 successes), and **a forked child and an
  exec'd child both stayed blocked**. So a block cannot be escaped by spawning.
- **It works on the D-015 kernel floor.** Identical results on **5.15** and
  **6.1**, which matters because `socket cgroupv2` matching is the newest thing
  the response design depends on.
- **Domain blocking is not a thing nftables does.** There is no DNS matching, so
  "block by domain" can only be resolve-then-set. The set path is cheap
  (10,000 addresses inserted in 18–19 ms), but the TTL and rotation problem is
  real and this spike does not solve it (§4.3).
- **The one thing to fix before shipping:** a blocked connection **hangs**
  rather than failing fast. `reject` and `drop` were indistinguishable to the
  application — both appeared as a timeout — whereas the cgroup rule produced an
  immediate refusal. A hang looks like a broken network; a refusal looks like a
  block (§4.2).

Neither option in the row's "if it fails" column is needed: IP/domain blocking
works and per-program blocking is practical, so there is nothing to defer and no
H4 interview question to settle first.

## 2. Numbers

Both guests are qcow2 overlays on cached cloud images, run by
`run-guest.sh` with **no root on the host**. Full serial logs in
`logs/guest-s4-*.log`, summaries in `logs/matrix-s4.jsonl`, host and guest
details in `logs/environment.txt`.

| | Debian 12 | Ubuntu 22.04 |
|---|---|---|
| kernel | 6.1.0-53-cloud-amd64 | **5.15.0-194-generic** (the D-015 floor) |
| nftables | v1.0.6 | v1.0.2 |
| `nft` command returns in | **2 ms** (46 ms on the first call of a run) | **2 ms** (29 ms first call) |
| worst observed time to blocked | 104 ms | 754 ms *(one outlier, see below)* |
| worst undo | 25 ms | 27 ms |
| manner of an `ip daddr` block | **TIMEOUT** | **TIMEOUT** |
| 10,000-element set insert | 19 ms, set holds 10,000 | 18 ms, holds 10,000 |
| per-program (cgroup v2) | **selective**, manner **REFUSED** | **selective**, manner **REFUSED** |
| cgroup block inherited by fork and exec | **yes** | **yes** |
| checks | **7 pass / 0 fail** | **7 pass / 0 fail** |

### 2.1 What "applies in < 1 s" actually measures

`nft` is synchronous: when the command returns, the rule is in the kernel. That
is **2 ms**. The "observed" column is slower only because of how the spike
notices — it polls with an 80 ms socket timeout, and since a blocked connection
*times out* rather than being refused, the floor of that observation is the
timeout itself. So:

- the honest rule-application figure is **2 ms**
- the ~100 ms figures are **the spike's own probe timeout**, not the kernel
- the 754 ms outlier on 5.15 was a single first-cycle sample while
  `nft` itself took 29 ms; it still meets the mark, but it is one sample and it
  is the only number here with little margin

The first version of this spike reported "apply 418 ms" for everything, which
was a 400 ms probe timeout and nothing else. §3.1.

### 2.2 `reject` versus `drop`, from the application's side

| Verdict | What the spec implies | What the application saw |
|---|---|---|
| `reject` (`icmp port-unreachable`) | immediate, visible refusal | **TIMEOUT** — the connect hung |
| `drop` | silent discard | **TIMEOUT** — identical |
| `socket cgroupv2 … reject` | — | **REFUSED** — immediate |

Both `ip daddr` verdicts produced the same user-visible behaviour: a hang. The
cgroup match, with the same `reject` verdict, produced an immediate
`ECONNREFUSED`. That difference is not cosmetic — it decides whether a blocked
app shows "connection refused" or spins for 30 seconds — and nothing in the
specs picks one.

### 2.3 Per-program blocking, in detail

A cgroup at `/sys/fs/cgroup/s4app`, one prober moved into it and one left
outside, both hitting the same address every 100 ms. With
`socket cgroupv2 level 1 "s4app" reject` loaded:

| | in the cgroup | outside it |
|---|---|---|
| blocked | **12** (Debian) / 11 (Ubuntu) | **0** / 0 |
| still connecting | 8 / 9 | **20** / 19 |

Then, with the rule still loaded, a **forked** child and an **exec'd** child
were both refused. A per-app block that a program escapes by spawning a helper
would be worthless; this one does not.

### 2.4 Set capacity

10,000 addresses in one `nft -f` in 18–19 ms, and the set held exactly 10,000.
Set size is not the constraint on domain blocking; freshness is.

## 3. What surprised me

1. **Three of my own measurement bugs, and all three flattered or faked a
   result.** Worth listing because each is a trap for whoever builds the real
   thing:
   - A 400 ms probe timeout made every "apply" figure 418–427 ms. I was
     measuring my own timeout and would have written "nftables applies a block
     in ~0.4 s" into the specs. The truth is 2 ms.
   - `grep -c X f || echo 0` prints grep's own `0` **and** the echo's `0`,
     giving `0\n0`, which broke every arithmetic test after it and made a
     *working* per-program block report as a failure. The headline answer to
     this spike was wrong for one whole run because of a shell idiom.
   - `python3 -m http.server` is single-threaded, so a probe to a blocked
     address could stall the probe to the control address and make a correctly
     specific rule look broad.
2. **A reject rule also catches the replies.** The specificity check failed
   twice for a reason that took diagnostics to see: both test addresses were in
   one `/24`, so a connection to the control picked the *blocked* address as its
   source, and the server's SYN-ACK — addressed to the blocked address — was
   rejected. The rule was perfectly specific; the topology was wrong. In the
   product the Agent blocks remote addresses, so this will not bite, **unless
   someone blocks an address that is also one of the machine's own**, which is
   worth a guard.
3. **`reject` is not visibly different from `drop`** for `ip daddr` matches
   (§2.2). I expected `reject with icmp port-unreachable` to surface as an
   immediate refusal and it did not.
4. **`socket cgroupv2` already works on 5.15.** I expected the kernel floor to
   be the obstacle to per-program blocking and it is not.
5. **cgroup membership is inherited through `exec`,** which is what makes this a
   real per-app block rather than a per-process one.

## 4. Scope consequence

### 4.1 Per-program blocking is feasible — so the scope question is now a product one

`03-agent` specs `response.block_ip`. S4 shows a per-**program** block is
practical on every supported kernel, selective, and inescapable by forking. That
removes the technical reason to ship only IP blocking, and it is exactly what the
row anticipated users would want ("as Little Snitch does").

This needs a decision, because it adds a capability rather than fixing one:
**propose `response.block_program`, implemented as a cgroup the Agent owns plus
an `nft socket cgroupv2` rule.** Two things it depends on, both of which should
be stated with it:

- the Agent must be able to put an existing process into a cgroup it controls,
  which means moving a running PID into `/sys/fs/cgroup/<symbiot>/…` — a
  privileged operation it already has (`CAP_SYS_ADMIN`), but one that **moves the
  process out of whatever cgroup systemd or the desktop put it in**, with
  consequences for resource limits and for whatever else manages that tree. That
  interaction is unexamined and is the real risk, not the nftables part.
- `S10`/`D-072` withheld `ProtectControlGroups` from the systemd unit precisely
  so this would be possible. That withholding is now justified by a measurement
  — worth noting in D-072.

### 4.2 `03-agent/08-response-modules/response` must choose `reject` or `drop`, and say why

Measured, both look the same to the app (a hang), while the cgroup path gives an
immediate refusal. The specs should say which behaviour a blocked connection
gets, because it is user-visible:

- a **hang** is indistinguishable from a broken network and will generate
  "Symbiot broke my internet" reports
- an immediate **refusal** reads as a block, and is what a user who just clicked
  "block" expects

Recommend specifying an immediate refusal wherever the kernel will give one, and
**stating plainly in the plain-language layer what the user will see in the
blocked app** — "the app will say it cannot connect" is a different promise from
"the app will hang".

### 4.3 Domain blocking needs a stated refresh story, not just a set

nftables cannot match a name. The only implementation is resolve → set →
keep fresh, and S4 measured only the easy half: inserting 10,000 addresses takes
19 ms. Unmeasured and unspecified:

- **who re-resolves, and how often.** A CDN name rotates addresses within a TTL;
  a set populated once is stale within minutes.
- **what happens between the DNS answer and the set update** — the window in
  which the blocked domain is reachable.
- whether the block hooks the DNS answer the Agent already sees
  (`capture.dns`), which would close that window and is the obvious design
  given S3's attribution work, but is not what any spec says today.
- IPv6: only `ipv4_addr` sets were exercised.

Until that is specified, "block by domain" over-promises. The honest v1
statement is that Symbiot blocks the addresses a domain resolves to *now*, and
re-checks on every DNS answer it observes.

### 4.4 Guard against blocking the machine's own addresses

§3.2 is a test artifact, but it points at a real edge: a reject rule on an
address that is also local breaks traffic whose *replies* are addressed to it.
`response.block_ip` should refuse, or warn, when asked to block an address bound
to a local interface.

### 4.5 The guest harness is now committed, which it was not before

`run-guest.sh` boots a throwaway guest, runs a script in it as root and collects
the serial output, with **no host root**: a qcow2 overlay per run, an `xorriso`
NoCloud seed, QEMU user-mode networking. The equivalent harness for S1 and S10
lived in a session scratchpad and was never committed, so **those two results
cannot be reproduced the way their `RESULT.md` files describe.** This one takes
the guest script as an argument, so S11, S12 and any kernel-matrix re-run can
use it, and S1/S10 could be re-run against it to restore their reproducibility.

### 4.6 Honest limits of this spike

- **Everything is inside one guest.** Targets are local addresses on dummy
  interfaces, not remote hosts — the §1 rules forbid third-party hosts, and
  block latency is kernel behaviour. But that means **no NAT, no routing, no
  conntrack state across a real path**, and the `reject`-versus-`drop` manner
  (§2.2) could differ for a genuinely remote destination. **This is the finding
  most likely to change with a real network path** and is worth re-checking
  against a remote target in a lab before §4.2 is written into a spec.
- **Two kernels, both x86_64.** No Pi, no arm64 — the same gap as every other
  spike. nftables is architecture-independent in principle, but unverified here.
- **No IPv6.** Sets, rules and probes are all IPv4.
- **No `conntrack`, no established-connection teardown.** A block applied while
  a connection is already open was not tested, and that is the common case: the
  user blocks something that is *currently* talking. Whether existing flows are
  cut or merely prevented from reopening is unmeasured and matters to the user.
- **The cgroup was created by hand**, not by moving a real running application
  out of its systemd scope — which §4.1 names as the actual risk.
- **No audit trail check.** The row's pass mark says nothing about it, but
  `response` specs require audit entries for every action; none was exercised.
- The 754 ms outlier on 5.15 is one sample and unexplained.

## 5. What it would take to turn a fail into a pass

Nothing — it passes. The work this creates is specification work, not
engineering risk: a decision on `response.block_program` (§4.1), picking
`reject` or `drop` and saying what the user sees (§4.2), and a refresh story for
domain blocking (§4.3). The one measurement worth redoing before trusting §4.2
is the `reject`/`drop` manner against a genuinely remote destination (§4.6).

## How to reproduce

```sh
cd spikes/S4
./run-guest.sh guest/s4.sh debian-12 2048     # kernel 6.1
./run-guest.sh guest/s4.sh ubuntu-2204 2048   # kernel 5.15, the D-015 floor
```

Needs `qemu-system-x86_64`, `xorriso`, KVM and the cached cloud images in
`~/.cache/symbiot-s1-vms/`. **No root on the host**: the guest runs the script as
root, which is where the privilege is needed. Each run prints `S4_CHECK` lines
and one `S4_SUMMARY {...}`, and leaves the full serial log in `logs/`.

Unprivileged user namespaces are blocked on this host
(`kernel.apparmor_restrict_unprivileged_userns=1`), so `unshare -rn` is not an
alternative — a guest is the only no-root route to nftables.
