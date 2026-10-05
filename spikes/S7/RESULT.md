# S7 — Is per-app TLS inspection workable on a normal desktop?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S7 · **Decision touched:** D-028
**Run:** 2026-10-03; Firefox arm same day, Chrome arm 2026-10-04, **Chromium policy arm 2026-10-05** · **Time box:** 3 days · **Used:** about four hours
**Pass mark:** works for browsers and curl; pinned apps fail visibly

## 1. Answer

**PASS.** 12 of 14 checks pass, one is a note (HTTP/3, untestable here) and one
is a **deliberate negative result**: check 12 records that installing the CA in
Chromium's NSS user database is *not* sufficient, which is the finding that led
to the mechanism that is.

All three clauses of the pass mark are met. **"Works for browsers" needed two
different mechanisms to get there** — Firefox trusts the CA from its own profile
NSS database, and Chromium trusts it only from an **enterprise policy**
(`CACertificates`), never from the NSS user db. So `tls-interception` has **three
trust paths, not one**, and all three are now measured rather than assumed
(§2.1, §2.5, §4.5).

*(Verdict history, kept visible rather than silently overwritten. PARTIAL first,
because no browser had been run. PASS once Firefox was verified. PARTIAL again on
2026-10-04 when the Chrome arm failed. PASS now that the policy path is measured
with a control. **Four moves, each because the evidence moved** — and the two
interesting ones are the downgrades, because each exposed a trust store the specs
did not know about.)*

| Pass-mark clause | Result |
|---|---|
| works for **curl** | **met** — curl gets the origin's body back through an intercepting proxy on system trust alone, and the proxy sees the plaintext |
| works for **browsers** | **met, by two different mechanisms** — **Firefox 153.4.0esr** trusts the CA from its own profile NSS database (§2.4). **Chromium 154.0.8037.92** refuses it from the NSS user db (`ERR_CERT_AUTHORITY_INVALID`) but **accepts it from a `CACertificates` managed policy**, with the NSS entry deleted and a control confirming the policy is what grants the trust (§2.5) |
| **pinned apps fail visibly** | **met** — `curl --pinnedpubkey` refuses with exit **90** (pinned key mismatch) and says so; the control proves the pin itself is good, since the same pin succeeds when the proxy is bypassed |

**The Chromium story in one line:** it is not that interception fails for
Chrome, it is that **Chrome does not take a root from the place the obvious
implementation would put it.** `certutil` writes to `~/.pki/nssdb`, reports
success and lists the CA, and Chromium still answers
`ERR_CERT_AUTHORITY_INVALID`; the same CA in a managed-policy file works. **So
`tls-interception` has three trust paths to manage, not the one the spec
mentions** (§4.1, §4.5), and the Chromium one is root-owned and system-wide
rather than per-user — a different kind of act from writing a browser profile,
which D-028's consent has to cover under that description.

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
| Chromium family | an **enterprise policy** — `CACertificates` in `/etc/chromium/policies/managed/` (root-owned, system-wide, per vendor) | **works** — Chromium completed TLS with the minted leaf and the proxy inspected the request **with the NSS entry deleted**. `certutil` into `~/.pki/nssdb` is **not sufficient** and never was: the CA installs and lists, and Chromium answers `ERR_CERT_AUTHORITY_INVALID` (§2.5, §4.5) |

These are **separate stores with separate tooling**. A user who trusts the CA
system-wide still has a browser that does not, and vice versa. Nothing in
`03-agent/09-traffic-and-privacy/tls-interception` says *any* of them must be
handled beyond the system store (§4.1).

The third row is the one this spike got wrong twice — first by assuming NSS
covered both browsers, then by assuming the fix without measuring it.
`~/.pki/nssdb` is widely documented as "where Chrome on Linux keeps its
certificates", and it *is* where `certutil` writes — but writing there did not
make Chromium trust the CA, and only running Chromium showed that. **An install
that reports success is not a trust store that works**; the only proof is a
browser completing a handshake. The same standard is why the policy row says
"works" rather than "should work": it was measured, with a control.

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

### 2.5 Chrome: why NSS fails, and what works instead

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
user-installed root from the NSS user database as authoritative.** The supported
path for an administratively added root is the **enterprise policy**
`CACertificates` (Chrome 131+), which `certutil` cannot write — and that is now
measured, not inferred.

#### The policy path, with a control

The CA was written as base64 DER (1,128 characters) into a managed-policy file in
all three candidate directories — `/etc/chromium/policies/managed/`,
`/etc/chromium-browser/...` and `/etc/opt/chrome/...` — because which one a build
reads is a **packaging** choice, not a Chrome one, and writing all three removes
file placement as an explanation for a failure.

| Arm | CA reachable via | Inspected | Handshake failures | Body matched |
|---|---|---|---|---|
| check 12 | NSS user db only | **0** | **2** | no |
| 13b | policy **+** NSS | 1 | 0 | yes |
| **13c** | **policy only** (NSS entry deleted, `0` left in the db) | **1** | **0** | **yes** |
| **13d control** | **neither** | **0** | **2** | no |

**13c against 13d is the whole result.** The only difference between them is
whether the policy file exists; removing it takes the trust away. That makes the
pass attributable to `CACertificates` and to nothing else — in particular not to
the system trust store, which this guest also installed the CA into and which
check 12 had already shown Chromium ignores.

Reproduced across two runs (2026-10-05), identically.

### 2.6 Cost, and the fix for most of it

**The same script on the same image, four runs.** The rightmost is the one in
`logs/`.

| | run 1 (10-03) | run 2 (10-04) | run 3 (10-05) | run 4 (10-05, in `logs/`) |
|---|---|---|---|---|
| mean per request through the proxy | 83 ms | 111 ms | 83 ms | **84 ms** |
| mean per request direct | 7 ms | 10 ms | 8 ms | **9 ms** |
| leaf minting, 6 hostnames, median | 265 ms | 263 ms | — | **331 ms** |
| leaf generation, RSA-2048 | 237 ms | 366 ms | 139 ms | **140 ms** |
| leaf generation, EC P-256 | 28 ms | 36 ms | 28 ms | **34 ms** |
| **EC advantage** | 8.5× | 10× | 5× | **4×** |

**Read the shape, not the figures.** Per-request cost is the steadiest thing
here — 83, 111, 83, 84 ms against 7–10 ms direct, so interception costs roughly
**an order of magnitude per request** in a Python proxy, and the structural part
of that is one extra TLS handshake. **RSA keygen is the noisiest**, swinging
139–366 ms across four runs of identical code, which drags the EC advantage over
a **4–10×** range. So even the ratio has to be quoted as a range: EC is
*several times* cheaper, reliably, and the exact multiple is not a property of
the algorithms but of what else the host was doing.

That is worth stating plainly because this write-up quoted "237 ms" and "8.5×"
as though they were precise, from a run whose log a later arm had overwritten.
**A single measurement of a keygen on a contended VM is not a number, and it
reads exactly like one** — the same defect S1, S2, S6, S9 and S10 each found in
a spec budget, found here in our own evidence.

Minting is a **first-connection** penalty per host, paid once and cached. At
~300 ms it is visible as a stall on the first visit to every new site; at ~30 ms
it is not. The proxy used RSA because that is the default nobody thinks about.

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
9. **I built an indirect precondition where a direct control was available, and
   it nearly cost me the result.** Before trusting the policy arms I wanted proof
   the policy file had been *read* at all — otherwise "the policy does not work"
   and "the file was in the wrong directory" look identical. So I put a
   `URLBlocklist` entry in the same file and checked whether Chromium blocked a
   host. **It did not fire** — while `CACertificates` from that same file
   demonstrably worked. Because I had made the probe a *gate*, the script
   reported "the remedy stays unmeasured" on top of a clean, controlled positive
   result, and I nearly wrote that up as the finding.

   The precondition I actually needed was already in the experiment: **13d. If
   removing the policy removes the trust, the policy was both read and
   load-bearing** — which is precisely what the probe was trying to approximate,
   measured directly instead of inferred. The probe is now reported, not
   believed. Its signal also differed between the two runs (one showed handshake
   attempts to the blocked host, the other none), which says the *detection* was
   unreliable — a block page's text is not reliably in `--dump-dom` — rather than
   the policy being unreliable. **When a direct control is available, do not build
   an indirect proxy for it and then outrank the control with it.**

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

RSA-2048 minting costs **several times** what EC P-256 does for the same security
level — **4–10× across four runs** (§2.6), the spread being host noise rather
than anything about the algorithms. First-visit latency is the most visible cost
of interception to a user, so that reduction for a one-line change of key type
belongs in the spec rather than being rediscovered. Specify the key type, and
specify a **pre-generated key pool** so even the ~30 ms is off the connection
path. Do **not** specify a target in milliseconds: §2.6 shows that number is not
reproducible on a loaded machine.

### 4.5 Chromium needs an enterprise-policy trust path, and someone must own it

Measured (§2.5), in both directions: with the CA installed and listed in
`~/.pki/nssdb` at `C,,`, Chromium 154 answers `ERR_CERT_AUTHORITY_INVALID`; with
the same CA in a `CACertificates` managed policy **and the NSS entry deleted**, it
completes the handshake and the proxy inspects the request; with the policy
removed again, it refuses. So the spec must name the Chromium path explicitly,
and each part of it is a decision rather than an implementation detail:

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

**Measured, as of 2026-10-05** (§2.5): a `CACertificates` policy makes Chromium
trust the CA with the NSS entry deleted, and removing the policy takes the trust
away. The mechanism is settled; what remains unmeasured is the *management* of
it — Edge, Brave and the other forks were not tested, and no policy was ever
*removed and verified gone* (§4.6).

### 4.6 Untested and worth its own work: turning it off

This spike only turned interception **on**. Nothing verified that removing the CA
from both stores restores the previous state, that in-flight connections survive
the switch, or that a half-removed CA cannot linger. For a feature whose whole
premise is opt-in (D-028), **the off switch is as load-bearing as the on switch**
and is completely unmeasured.

### 4.7 Honest limits of this spike

- **One Chromium, one policy directory that mattered.** The policy path is
  measured on Chromium 154 from the Debian archive. **Edge, Brave, Vivaldi and
  Opera are untested**, and because the file was written to all three candidate
  directories at once, *which* directory this build actually read was never
  isolated — the spec needs that per vendor (§4.5).
- **Removing the policy was never verified as a removal.** 13d deletes the file
  to serve as a control, which shows trust disappears for a *fresh* profile. It
  does not show that an already-running browser drops the CA, or that nothing is
  cached — and §4.6's off switch is exactly where that matters.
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

## 5. Where this leaves D-028

**Per-app TLS inspection is workable, and nothing here threatens D-028.** TLS is
terminated and re-originated, the proxy reads plaintext, HTTP/2 survives, both
browsers the row names work through it, and pinned clients fail cleanly with a
named error — the behaviour that matters most for trust.

What the spike changed is **how much the feature has to own**. It is not one CA
install, it is **three**, with three different mechanisms, two different scopes
(per-user profile, system-wide policy) and no shared removal path:

| Client | Store | Scope | Installed by |
|---|---|---|---|
| curl and anything using OpenSSL | system | system-wide | `update-ca-certificates` |
| Firefox | NSS, **per profile** | one user, one profile | `certutil -d sql:…` |
| Chromium family | **enterprise policy** | system-wide, **root**, per vendor | a managed-policy JSON file |

All of the remaining work is specification, not feasibility: name the three
stores and the removal path (§4.1, §4.5), specify the ALPN rule (§4.2), take a
position on QUIC (§4.3), and specify EC leaves and a key pool (§4.4).

**Two things deserve to outrank the rest**, because they are where this design
can mislead a user rather than merely cost them latency:

1. **QUIC/HTTP/3 is invisible to this design** (§4.3) and a growing share of
   browser traffic. The Console must say what it cannot see.
2. **The off switch is wholly unmeasured** (§4.6) and now has three stores to
   clean, one of them a root-owned file that survives profile resets. A CA left
   behind is a lasting weakening of the user's security, which is a worse failure
   than not shipping the feature.

**On cost:** interception multiplies per-request latency by roughly an order of
magnitude in a Python proxy — the structural part being one extra TLS handshake,
not the Python — plus a first-connection stall that EC largely removes. The
absolute figures in §2.6 should not be carried into a spec; the ratios should.

## How to reproduce

```sh
cd spikes/S7
./run-guest.sh guest/s7.sh debian-12 2048 "guest/proxy.py:/usr/local/bin/proxy.py"
```

Needs `qemu-system-x86_64`, `xorriso`, KVM and the cached cloud images; the guest
installs `libnss3-tools`, `nginx-light`, `firefox-esr` and `chromium` itself.
**No root on the host** — the guest does the CA installation, which is the part
you would not want run on a real machine.

The two browser installs dominate the runtime, so the harness takes
**`S7_DEADLINE`** (seconds, default 1800; it was 900 before the browser arms).
The guest needs roughly **600 s of its own time**, but wall time is not guest
time: with another VM resident on the host this guest got about a quarter of real
time and 1800 s expired while it was still installing Firefox, at 253 s of guest
clock having used one minute of CPU. **A run that stops mid-install has hit the
deadline on a contended host, not found a different answer** — raise
`S7_DEADLINE` rather than editing the script. Note that a timed-out run
overwrites `logs/` before it fails, so save the previous log first if it still
matters.

Each run prints `S7_CHECK` lines against each clause of the pass mark, an
`S7_SUMMARY` JSON line, and the proxy's own stats (mint times, ALPN view, and the
plaintext first lines it observed) to `/tmp/s7-proxy-stats.json` inside the guest,
echoed into the serial log.
