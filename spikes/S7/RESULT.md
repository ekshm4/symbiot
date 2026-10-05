# S7 — Is per-app TLS inspection workable on a normal desktop?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S7 · **Decision touched:** D-028
**Run:** 2026-10-03; Firefox arm same day, **Chrome arm 2026-10-04** · **Time box:** 3 days · **Used:** about three hours
**Pass mark:** works for browsers and curl; pinned apps fail visibly

## 1. Answer

**PARTIAL.** 11 of 12 checks pass. Two of the three pass-mark clauses are met
outright; **"works for browsers" is half-met** — Firefox works, **Chromium
refuses the minted leaf**, and the reason is a *third* trust store that neither
this spike nor the specs knew about (§2.5, §4.5).

*(Verdict history, kept visible rather than silently overwritten. This write-up
first recorded PARTIAL, because no browser had been run. It became PASS once
Firefox was installed and verified. It is PARTIAL again because the row names
**Firefox, Chrome and curl**, and the Chrome arm — run on 2026-10-04 — fails.
The verdict moved twice because the evidence moved twice, in both directions.)*

| Pass-mark clause | Result |
|---|---|
| works for **curl** | **met** — curl gets the origin's body back through an intercepting proxy on system trust alone, and the proxy sees the plaintext |
| works for **browsers** | **half-met** — **Firefox 153.4.0esr**, with the CA in its own profile NSS database, completed TLS against our minted leaf and the proxy inspected its request, with **0 handshake rejections** (§2.4). **Chromium 154.0.8037.92 fails** with the same CA at `C,,` trust in `/root/.pki/nssdb`: `ERR_CERT_AUTHORITY_INVALID`, 0 inspected requests (§2.5) |
| **pinned apps fail visibly** | **met** — `curl --pinnedpubkey` refuses with exit **90** (pinned key mismatch) and says so; the control proves the pin itself is good, since the same pin succeeds when the proxy is bypassed |

**The Chromium failure is a missing trust path, not a broken proxy.** An
`--ignore-certificate-errors` control run through the same proxy is inspected
cleanly — body matched, 0 handshake errors — so the proxy carries Chromium's
traffic fine and the one variable left is whether Chromium accepts the CA. It
does not, and `certutil` cannot make it: Chromium-family browsers need an
**enterprise-policy** trust path. **So `tls-interception` has three trust stores
to manage, not the two this spike reported a day earlier** (§4.1, §4.5).

**HTTP/2 survives interception** — negotiated `h2` end to end against an
h2-capable nginx origin, with the proxy seeing the plaintext `PRI * HTTP/2.0`
preface. That was one of the row's two named risks.

**HTTP/3 is the other, and the answer is that this design cannot see it at all.**
QUIC is UDP and never traverses a CONNECT proxy. An interception design has to
either block QUIC so clients fall back to TCP, or let it pass uninspected — and
"uninspected" means the Deep Inspection Console is blind to a growing share of
real traffic. That is a design consequence for D-028, not a bug (§4.3).

**The costs are real and both have fixes:**
- **+101 ms per request** (111 ms through the proxy against 10 ms direct). The
  proxy is Python, so the absolute number is not the Agent's — but **two TLS
  handshakes instead of one is structural** and does not go away. An earlier run
  of the identical script measured 83 against 7 ms; read this as *tens of
  milliseconds, dominated by the extra handshake*, not as a precise figure
  (§2.6).
- **263 ms median (478 ms worst) to mint a leaf** for a first-seen host, because
  the proxy generates RSA-2048. Measured against the alternative: **EC P-256 is
  36 ms against RSA's 366 ms, 10× cheaper**, same security level (§2.6).

## 2. Numbers

Debian 12 guest, kernel 6.1.0-53, OpenSSL 3.0.22, curl 7.88.1, nginx 1.22.1, via
`run-guest.sh` with **no root on the host**. Firefox 153.4.0esr and Chromium
154.0.8037.92 from the Debian 12 archive. Everything is inside the guest — §1
forbids third-party hosts — so the origin is local nginx with its **own separate
CA**, giving the proxy a real certificate to verify upstream rather than a
self-signed shortcut. Raw output in `logs/guest-s7-debian-12.log`, which is the
**2026-10-04 run including the Chrome arm**; it replaced the first run's log, and
§2.6 records what that cost in reconciling figures.

Explicit CONNECT proxying is used rather than transparent nftables redirection.
The TLS and trust-store mechanics this spike is about are identical; only how
traffic arrives differs. §4.7 records that the transparent path is untested.

### 2.1 Trust stores — there are three, and the specs mention one

| Store | Installed by | Result |
|---|---|---|
| system (`/usr/local/share/ca-certificates` + `update-ca-certificates`) | one file copy and one command | **works** — "1 added"; curl trusts it with no flags (§2.2) |
| NSS, **per Firefox profile** (`<profile>/cert9.db`) | `certutil -A -d sql:… -t "C,,"` | **works** — Firefox completed TLS with the minted leaf (§2.4) |
| Chromium family | `certutil` into `~/.pki/nssdb` — **not sufficient** | **fails** — the CA installs and lists, and Chromium still answers `ERR_CERT_AUTHORITY_INVALID`. Needs an **enterprise policy** instead (§2.5, §4.5) |

These are **separate stores with separate tooling**. A user who trusts the CA
system-wide still has a browser that does not, and vice versa. Nothing in
`03-agent/09-traffic-and-privacy/tls-interception` says *any* of them must be
handled beyond the system store (§4.1).

The third row is the one this spike got wrong on its first pass. `~/.pki/nssdb`
is widely documented as "where Chrome on Linux keeps its certificates", and it
*is* where `certutil` writes — but writing there did not make Chromium trust the
CA, and only running Chromium showed that. **An install that reports success is
not a trust store that works**; the only proof is a browser completing a
handshake.

### 2.2 Interception works, and the proxy really does see plaintext

```
curl -x http://127.0.0.1:8080 https://origin.s7.test/   ->  s7-origin-ok
proxy observed first line                               ->  'PRI * HTTP/2.0'
ALPN negotiated                                         ->  client h2 / upstream h2
curl --http2 reported                                   ->  HTTP/2
```

The `PRI * HTTP/2.0` is the HTTP/2 connection preface in cleartext, which is the
proof that TLS was terminated and re-originated rather than tunnelled.

### 2.3 Pinning fails, visibly, and for the right reason

| Request | Result |
|---|---|
| `curl --pinnedpubkey sha256//…` **through the proxy** | **fails, exit 90** — pinned key mismatch |
| the same pin **bypassing the proxy** (control) | **succeeds** |

The control matters: without it, a failure could just mean a wrong pin. Exit 90
is a named, specific error — the client knows why it failed and can say so, which
is what "fail visibly" has to mean.

### 2.4 The browser, verified rather than assumed

`firefox-esr` installed in the guest, the CA added to a fresh profile's own NSS
database with `certutil -t "C,,"`, the profile pointed at the proxy, and the
origin loaded with `--headless --screenshot`.

| | |
|---|---|
| Firefox | **153.4.0esr** |
| CA entries in the profile's NSS db | 1 |
| proxy saw | **1 inspected request, 0 client-handshake rejections**, 3 connections |
| Firefox exit / screenshot | rc=0, 21,651-byte PNG |

**The proof is the proxy's log, not the browser's exit code.** A headless Firefox
exits 0 and writes a screenshot even when it renders a certificate error page, so
rc=0 proves nothing on its own. What is unfakeable is that the proxy completed a
TLS handshake with its minted leaf and read the plaintext request — if Firefox
had rejected the CA, the proxy would have recorded a `client_handshake` error
instead, and it recorded none.

One pref turned out to matter and is worth knowing:
**`network.proxy.allow_hijacking_localhost`**. Firefox bypasses proxies for
localhost by default, and the test origin resolves to 127.0.0.1, so without it the
browser never reaches the proxy at all and the result looks like a silent failure
rather than a configuration miss.

### 2.5 Chrome, and why it fails

Same guest, same proxy, same CA — installed into `/root/.pki/nssdb` with
`certutil -t "C,,"`, listed and confirmed present (1 entry) — then
`chromium --headless --dump-dom https://origin.s7.test/` through the proxy.

| Run | Trust | Result |
|---|---|---|
| treatment | CA in `~/.pki/nssdb` at `C,,` | **rejected** — `inspected_host=0`, `hs_host=2`, body-match **0** |
| **control** | `--ignore-certificate-errors` | **inspected** — `inspected_host=1`, `hs_host=0`, body-match **1** |

| | |
|---|---|
| Chromium | **154.0.8037.92** (Debian 12 package) |
| CA entries in `/root/.pki/nssdb` | 1 |
| proxy saw (treatment) | **0 inspected requests, 2 client-handshake failures** for `origin.s7.test`, 0 for any other host |
| proxy's TLS error | `SSLV3_ALERT_CERTIFICATE_UNKNOWN` — *the client* rejected *our* certificate |
| Chromium's own error | `net_error -202` = **`ERR_CERT_AUTHORITY_INVALID`** |

**The control is what makes this a finding rather than a shrug.** "The browser
rejected the leaf" and "the request never reached the proxy" produce the same
zero inspected requests. Removing exactly one variable — certificate validation —
makes the same browser, proxy and URL work end to end, which puts the cause
inside trust-store acceptance and nowhere else.

**The error code narrows it further.** Chromium distinguishes its certificate
failures, and `-202` is specifically *unknown authority*:

- not `-150` (`ERR_CERT_PINNED_KEY_NOT_IN_CERT_CHAIN`), so this is not pinning,
- not `-213` (`ERR_CERT_VALIDITY_TOO_LONG`), so the 30-day leaf is acceptable,
- not a name mismatch — the leaf carries `subjectAltName=DNS:origin.s7.test`.

And both certificates are well formed for Chrome's own rules: the leaf is
`basicConstraints=CA:FALSE`, `extendedKeyUsage=serverAuth`, SAN present, 30 days;
the CA is `basicConstraints=critical,CA:TRUE,pathlen:0` with
`keyUsage=critical,keyCertSign,cRLSign`. Nothing about the certificates explains
the refusal. **What explains it is that modern Chromium does not take a
user-installed root from the NSS user database as authoritative**; the supported
path for an administratively added root is the **enterprise policy**
`CACertificates` (Chrome 131+), which `certutil` cannot write. That is a spec
consequence, not a spike bug (§4.5).

### 2.6 Cost, and the fix for most of it

| | this run (in `logs/`) | first run (2026-10-03) |
|---|---|---|
| mean per request through the proxy | **111 ms** | 83 ms |
| mean per request direct | **10 ms** | 7 ms |
| leaf minting, 6 distinct hostnames (RSA-2048, in-proxy) | median **262.6 ms**, max **478 ms** | median 265 ms, max 471 ms |
| leaf generation benchmark, mean of 5 | RSA-2048 **366 ms** · **EC P-256 36 ms** | RSA 237 ms · EC 28 ms |

**Both columns are the same script on the same image, and only the right-hand
one was in this write-up until the Chrome arm overwrote the log it came from.**
Minting is stable (263 against 265 ms median); the per-request and keygen means
move 34–55% between runs on a shared-CPU guest. So the figures to carry forward
are the **ratios**, which hold: interception costs about **an order of magnitude
per request** in a Python proxy, and **EC is 8.5–10× cheaper to mint than
RSA-2048**. Quoting 83 ms or 237 ms as precise would be quoting noise — the same
defect S1, S2, S6, S9 and S10 each found in a budget that names a number without
naming its method.

Minting is a **first-connection** penalty per host, paid once and cached. At
263 ms it is visible as a stall on the first visit to every new site; at 36 ms it
is not. The proxy used RSA because that is the default nobody thinks about.

The steady-state figure should not be read as the Agent's: this proxy is
Python and relays with `select` in userspace. What **is** structural is two TLS
handshakes per connection instead of one, and that the proxy must verify upstream
properly (it does — `create_default_context` against the origin CA) so it cannot
cheat its way to being faster.

## 3. What surprised me

1. **Getting ALPN ordering wrong silently breaks every HTTP/2 client**, and I did
   it. The first version wrapped the **client** first, offering `h2` and
   `http/1.1`, then connected upstream — which negotiated `http/1.1`. curl
   cheerfully spoke h2 to the proxy, which relayed HTTP/2 frames to an HTTP/1.1
   server. Every request returned empty while the proxy logged `PRI * HTTP/2.0`.
   **An intercepting proxy must negotiate upstream first and then offer the client
   exactly what upstream agreed to.** This is a real requirement, not a style
   point, and it is in no spec (§4.2).
2. **That bug also corrupted a measurement before I noticed.** The first timing
   run reported interception as *faster* than not intercepting — 36 ms against
   59 ms — because the proxied requests were failing fast. The timing loop now
   asserts a proxied request actually succeeds before it times anything.
3. **RSA-2048 keygen dominates first-connection latency**, at 366 ms against EC's
   36 ms. I expected signing or the extra handshake to dominate; it is key
   generation, and the fix is a one-line change of key type.
4. **Browsers do not use the system trust store at all.** Obvious once stated, but
   it means interception has to manage *two* trust stores with different tools,
   and a per-profile NSS database at that — which is also the thing a user cannot
   easily audit.
5. **HTTP/3 does not merely complicate interception, it bypasses the design.**
   QUIC never sends CONNECT. There is no "harder" here, only "blocked or blind".
6. **"Firefox and Chrome both use NSS" is the kind of true-sounding statement
   that costs you a verdict.** It is why §2.1 originally said *two* stores and
   why this write-up said PASS for a day. `certutil` writes to `~/.pki/nssdb`,
   reports success, and lists the CA — and Chromium still answers
   `ERR_CERT_AUTHORITY_INVALID`. **The install succeeding is not the same claim
   as the browser trusting it**, and only the second one is worth anything. I had
   verified the installer, not the trust.
7. **Counting handshake failures without attributing them to a host measured the
   wrong thing entirely.** My first version of the Chrome check reported
   "Chrome REJECTED the leaf" off two failures — but Chromium's background
   services (sync, component update, optimization hints) open connections to
   **pinned Google domains**, where refusing a minted leaf is exactly correct
   behaviour and says nothing about our CA. The check now disables background
   networking and attributes every failure per host (`hs_host` against
   `hs_other`, which is 0). **The right answer came out of a measurement that
   had been giving the right answer for the wrong reason.**
8. **A failure with no control says nothing**, and this is the second time in
   this spike that mattered (§3 item 2 is the first). "The browser rejected it" and
   "the request never reached the proxy" are indistinguishable from the outside.
   Both Chrome arms exist for that reason, and the control is what turns "Chrome
   doesn't work" into "Chromium does not honour an NSS-installed root".

## 4. Scope consequence

### 4.1 `tls-interception` must name all three trust stores, and who installs them

Measured: there are **three** independent trust paths with three different
mechanisms — the system store (`update-ca-certificates`), a **per-profile** NSS
database for Firefox (`certutil -d sql:…`), and an **enterprise policy** for
Chromium-family browsers, which `certutil` cannot supply (§4.5). The spec
mentions one. It should state:

- that all three are in scope, or that browsers are explicitly out of scope for
  v1 — but **not** that "browsers use NSS", which is the plausible half-truth
  this spike spent a verdict on,
- that the Agent writes into a user's browser profile — which is an intrusive act
  on a per-user path and needs the human-only consent D-028 already implies,
- how the CA is **removed** when inspection is turned off. Nothing was tested
  here about removal, and a CA left in a browser profile after the feature is
  disabled is a lasting weakening of that user's security (§4.6).

### 4.2 Specify the ALPN rule, because the obvious implementation is wrong

Add to the inspection spec: **negotiate ALPN upstream first; offer the client only
the protocol upstream accepted; never advertise a protocol you have not secured.**
§3 item 1 is what happens otherwise — every HTTP/2 client fails with an empty reply
and the cause looks like a server problem rather than the proxy.

### 4.3 D-028 needs a stated position on QUIC / HTTP/3

Interception as designed cannot see QUIC. The options are narrow and all
user-visible:

- **block UDP/443** so clients fall back to TCP, which works but is an active
  interference with traffic the user did not ask Symbiot to touch, and breaks
  anything QUIC-only,
- **let QUIC pass uninspected**, which means the Deep Inspection Console shows an
  incomplete picture and must *say so* rather than implying it sees everything,
- **inspect QUIC too**, which is a much larger piece of work than this spike.

My recommendation is the second, with the Console stating plainly what it cannot
see — it is the only one that does not interfere and does not mislead. Either way
D-028 should name it, because today the decision is silent on the protocol that
carries a large and growing share of browser traffic.

### 4.4 Use EC leaves, and say so

RSA-2048 minting is **366 ms against EC P-256's 36 ms** for the same security
level, and 237 against 28 ms in the earlier run — **an 8.5–10× reduction either
way** (§2.6). First-visit latency is the most visible cost of interception to a
user, so that reduction for a one-line change of key type belongs in the spec
rather than being rediscovered. Also worth specifying: a pre-generated key pool,
so even the 36 ms is off the connection path.

### 4.5 Chromium needs an enterprise-policy trust path, and someone must own it

Measured (§2.5): with the CA installed and listed in `~/.pki/nssdb` at `C,,`,
Chromium 154 answers `ERR_CERT_AUTHORITY_INVALID`, while the same request
succeeds through the same proxy when certificate validation is switched off. The
spec must therefore name the Chromium path explicitly, and each part of it is a
decision rather than an implementation detail:

- **Where the policy goes.** `CACertificates` in a managed-policy JSON file under
  `/etc/opt/chrome/policies/managed/` (and the Chromium and Edge equivalents) —
  a **root-owned, system-wide, per-vendor** path. That is a different kind of act
  from writing one user's browser profile, and D-028's human-only consent has to
  cover it under that description, not under "install a certificate".
- **Which browsers.** Chrome, Chromium, Edge, Brave, Vivaldi and Opera each read
  their own directory. Symbiot either enumerates them or states which are
  supported; silently supporting one is worse than supporting none, because the
  Console would then claim to inspect traffic it cannot see.
- **What happens when it is refused.** A user may well decline a system-wide
  browser policy. Interception must still work for curl and Firefox and the
  Console must **say which applications are uninspected** — the same honesty
  requirement §4.3 puts on QUIC.
- **Removal.** A CA left in a managed-policy file after inspection is switched
  off is worse than one left in a user profile: it is system-wide and survives
  profile resets. §4.6's off switch now has a third store to clean.

**Untested here:** no enterprise policy was written, so "the policy path makes
Chromium trust it" is a documented expectation, **not a measured result** — it is
the obvious next arm of this spike and the one that would close the browser
clause.

### 4.6 Untested and worth its own work: turning it off

This spike only turned interception **on**. Nothing verified that removing the CA
from both stores restores the previous state, that in-flight connections survive
the switch, or that a half-removed CA cannot linger. For a feature whose whole
premise is opt-in (D-028), **the off switch is as load-bearing as the on switch**
and is completely unmeasured.

### 4.7 Honest limits of this spike

- **Chromium fails and the fix is unverified.** The failure is measured and
  isolated (§2.5); the enterprise-policy remedy (§4.5) is **not** — no policy
  file was written and no Chromium run has ever trusted our CA. Edge, Brave and
  the other Chromium forks are untested entirely.
- **Explicit CONNECT proxying, not transparent interception.** The real design
  would likely redirect with nftables (which S4 showed works). The TLS mechanics
  are the same; SNI-based destination discovery and the redirect path are not
  tested.
- **HTTP/3 entirely untested** — this curl has no HTTP3 support, and the design
  cannot carry QUIC anyway (§4.3).
- **One origin, localhost, one certificate chain.** No real-world chain quirks:
  no intermediate CAs, no OCSP or CRL, no stapling, no client certificates, no
  session resumption measurement, no TLS 1.3 early data, no SNI-less clients, no
  IP-literal connections.
- **No pinned *application*, only `curl --pinnedpubkey`.** Real pinned apps
  (mobile SDKs, some desktop clients) pin differently and may fail less
  visibly — the row says "a pinned app" and curl is a stand-in.
- **The proxy is Python**, so the 83 ms is not a prediction for the Agent; and it
  is single-process with a thread per connection, which is not how the real one
  would be built.
- **No concurrency or load measurement**, no memory figure, and no measurement of
  what interception costs when hundreds of connections open at once — which is
  the case that matters on a desktop.
- **Timing figures are run-to-run noisy** (§2.6): per-request and keygen means
  moved 34–55% between two runs of the same script on the same image. Only the
  ratios should be quoted.
- **One kernel for the browser arms.** Firefox and Chromium were both run on
  6.1 only; the other 11 checks are the ones with two-kernel coverage.
- `tls-interception` is **not in v1** (D-028 makes it opt-in and the row's own
  fallback is to defer it), so none of this is urgent.

## 5. What it would take to turn this into a pass

**One arm, and it is small:** write a Chromium managed-policy file with
`CACertificates`, install the CA through it instead of `certutil`, and re-run
check 12. If Chromium then completes the handshake and the proxy inspects the
request, the browser clause is met and S7 is a pass. If it does not, **D-028 has
a real problem** — it would mean Symbiot cannot inspect the traffic of the
browser family most users run, and the decision has to say so plainly rather than
implying the Console sees everything. Either outcome is worth more than any other
work left in this spike, which is why it is the recommendation.

Nothing else here is a feasibility risk. **The mechanism works**: TLS is
terminated and re-originated, the proxy reads plaintext, HTTP/2 survives, a real
browser (Firefox) works through it, and pinned clients fail cleanly with a named
error — the behaviour that matters most for trust. What is left is specification
work: name all three trust stores and the removal path (§4.1, §4.5), specify the
ALPN rule (§4.2), take a position on QUIC (§4.3), and switch to EC leaves (§4.4).

**The honest summary of the cost side** is that interception multiplies
per-request latency by roughly an order of magnitude in a Python proxy — of which
the structural part is one extra TLS handshake, not the Python — and adds a
first-connection stall that EC removes almost entirely.

## How to reproduce

```sh
cd spikes/S7
./run-guest.sh guest/s7.sh debian-12 2048 "guest/proxy.py:/usr/local/bin/proxy.py"
```

Needs `qemu-system-x86_64`, `xorriso`, KVM and the cached cloud images; the guest
installs `libnss3-tools`, `nginx-light`, `firefox-esr` and `chromium` itself.
**No root on the host** — the guest does the CA installation, which is the part
you would not want run on a real machine.

The two browser installs dominate the runtime (chromium alone is about 135 s of
`apt-get`), so the harness deadline is **1500 s**, raised from 900 s when the
Chrome arm was added. A run that reports 11 checks and no check 12 has hit the
deadline, not found a different answer.

Each run prints `S7_CHECK` lines against each clause of the pass mark, an
`S7_SUMMARY` JSON line, and the proxy's own stats (mint times, ALPN view, and the
plaintext first lines it observed) to `/tmp/s7-proxy-stats.json` inside the guest,
echoed into the serial log.
