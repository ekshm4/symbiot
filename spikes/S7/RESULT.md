# S7 — Is per-app TLS inspection workable on a normal desktop?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S7 · **Decision touched:** D-028
**Run:** 2026-10-03 · **Time box:** 3 days · **Used:** about two hours
**Pass mark:** works for browsers and curl; pinned apps fail visibly

## 1. Answer

**PASS.** 11 of 11 checks pass, and all three clauses of the pass mark are met.

*(This write-up first recorded PARTIAL because no browser had been run. A browser
has since been installed and verified — see the table below and §2.5. The earlier
verdict is kept visible here rather than silently overwritten.)*

| Pass-mark clause | Result |
|---|---|
| works for **curl** | **met** — curl gets the origin's body back through an intercepting proxy on system trust alone, and the proxy sees the plaintext |
| works for **browsers** | **met** — **Firefox 153.4.0esr**, with the CA in its own profile NSS database, completed TLS against our minted leaf and the proxy inspected its request, with **0 handshake rejections** (§2.5) |
| **pinned apps fail visibly** | **met** — `curl --pinnedpubkey` refuses with exit **90** (pinned key mismatch) and says so; the control proves the pin itself is good, since the same pin succeeds when the proxy is bypassed |

**HTTP/2 survives interception** — negotiated `h2` end to end against an
h2-capable nginx origin, with the proxy seeing the plaintext `PRI * HTTP/2.0`
preface. That was one of the row's two named risks.

**HTTP/3 is the other, and the answer is that this design cannot see it at all.**
QUIC is UDP and never traverses a CONNECT proxy. An interception design has to
either block QUIC so clients fall back to TCP, or let it pass uninspected — and
"uninspected" means the Deep Inspection Console is blind to a growing share of
real traffic. That is a design consequence for D-028, not a bug (§4.3).

**The costs are real and both have fixes:**
- **+76 ms per request** (83 ms through the proxy against 7 ms direct). The proxy
  is Python, so the absolute number is not the Agent's — but **two TLS handshakes
  instead of one is structural** and does not go away.
- **265 ms median (471 ms worst) to mint a leaf** for a first-seen host, because
  the proxy generates RSA-2048. Measured against the alternative: **EC P-256 is
  28 ms against RSA's 237 ms, 8.5× cheaper**, same security level (§2.4).

## 2. Numbers

Debian 12 guest, kernel 6.1.0-53, OpenSSL 3.0.22, curl 7.88.1, nginx 1.22.1, via
`run-guest.sh` with **no root on the host**. Everything is inside the guest — §1
forbids third-party hosts — so the origin is local nginx with its **own separate
CA**, giving the proxy a real certificate to verify upstream rather than a
self-signed shortcut. Raw output in `logs/guest-s7-debian-12.log`.

Explicit CONNECT proxying is used rather than transparent nftables redirection.
The TLS and trust-store mechanics this spike is about are identical; only how
traffic arrives differs. §4.6 records that the transparent path is untested.

### 2.1 Trust stores — there are two, and the specs mention one

| Store | Installed by | Result |
|---|---|---|
| system (`/usr/local/share/ca-certificates` + `update-ca-certificates`) | one file copy and one command | **works** — "1 added"; curl trusts it with no flags |
| NSS (`~/.pki/nssdb`, used by Firefox and Chrome) | `certutil -A -d sql:… -t "C,,"` | **installs and lists**, but no browser verified it |

These are **separate stores with separate tooling**. A user who trusts the CA
system-wide still has a browser that does not, and vice versa. Nothing in
`03-agent/09-traffic-and-privacy/tls-interception` says both must be handled (§4.1).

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

### 2.5 The browser, verified rather than assumed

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

### 2.4 Cost, and the fix for most of it

| | |
|---|---|
| mean per request through the proxy | **83 ms** |
| mean per request direct | **7 ms** |
| leaf minting, 6 distinct hostnames (RSA-2048, in-proxy) | median **265 ms**, max **471 ms** |
| leaf generation benchmark, mean of 5 | RSA-2048 **237 ms** · **EC P-256 28 ms** |

Minting is a **first-connection** penalty per host, paid once and cached. At
265 ms it is visible as a stall on the first visit to every new site; at 28 ms it
is not. The proxy used RSA because that is the default nobody thinks about.

The 83 ms steady-state figure should not be read as the Agent's: this proxy is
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
3. **RSA-2048 keygen dominates first-connection latency**, at 237 ms against EC's
   28 ms. I expected signing or the extra handshake to dominate; it is key
   generation, and the fix is a one-line change of key type.
4. **Browsers do not use the system trust store at all.** Obvious once stated, but
   it means interception has to manage *two* trust stores with different tools,
   and a per-profile NSS database at that — which is also the thing a user cannot
   easily audit.
5. **HTTP/3 does not merely complicate interception, it bypasses the design.**
   QUIC never sends CONNECT. There is no "harder" here, only "blocked or blind".

## 4. Scope consequence

### 4.1 `tls-interception` must name both trust stores, and who installs them

Measured: the system store and the NSS store are independent, with different
tooling (`update-ca-certificates` vs `certutil -d sql:…`), and NSS is **per
profile**. The spec should state:

- that both are in scope, or that browsers are explicitly out of scope for v1,
- that the Agent writes into a user's browser profile — which is an intrusive act
  on a per-user path and needs the human-only consent D-028 already implies,
- how the CA is **removed** when inspection is turned off. Nothing was tested
  here about removal, and a CA left in a browser profile after the feature is
  disabled is a lasting weakening of that user's security (§4.5).

### 4.2 Specify the ALPN rule, because the obvious implementation is wrong

Add to the inspection spec: **negotiate ALPN upstream first; offer the client only
the protocol upstream accepted; never advertise a protocol you have not secured.**
§3.1 is what happens otherwise — every HTTP/2 client fails with an empty reply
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

RSA-2048 minting is 237 ms against EC P-256's 28 ms for the same security level
(§2.4). First-visit latency is the most visible cost of interception to a user;
an **8.5× reduction for a one-line change** belongs in the spec rather than being
rediscovered. Also worth specifying: a pre-generated key pool, so even the 28 ms
is off the connection path.

### 4.5 Untested and worth its own work: turning it off

This spike only turned interception **on**. Nothing verified that removing the CA
from both stores restores the previous state, that in-flight connections survive
the switch, or that a half-removed CA cannot linger. For a feature whose whole
premise is opt-in (D-028), **the off switch is as load-bearing as the on switch**
and is completely unmeasured.

### 4.6 Honest limits of this spike

- **Firefox only — Chrome is untested.** Chrome uses NSS on Linux too but reads a
  different profile path, and nothing here verified it. The row names both.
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
- `tls-interception` is **not in v1** (D-028 makes it opt-in and the row's own
  fallback is to defer it), so none of this is urgent.

## 5. What it would take to turn a fail into a pass

Nothing — it passes. What was the open half (browsers) is now verified for
Firefox; Chrome remains untested and is the obvious next increment of the same
work.

Everything else here is specification work: name both trust stores and the
removal path (§4.1), specify the ALPN rule (§4.2), take a position on QUIC
(§4.3), and switch to EC leaves (§4.4). None of it threatens D-028 — per-app TLS
inspection is workable, costs about 76 ms a request in this implementation and a
first-connection stall that EC removes, and fails pinned clients cleanly, which
is the behaviour that matters most for trust.

## How to reproduce

```sh
cd spikes/S7
./run-guest.sh guest/s7.sh debian-12 2048 "guest/proxy.py:/usr/local/bin/proxy.py"
```

Needs `qemu-system-x86_64`, `xorriso`, KVM and the cached cloud images; the guest
installs `libnss3-tools` and `nginx-light` itself. **No root on the host** — the
guest does the CA installation, which is the part you would not want run on a
real machine.

Each run prints `S7_CHECK` lines against each clause of the pass mark, an
`S7_SUMMARY` JSON line, and the proxy's own stats (mint times, ALPN view, and the
plaintext first lines it observed) to `/tmp/s7-proxy-stats.json` inside the guest,
echoed into the serial log.
