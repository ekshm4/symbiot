# S7 — per-app TLS inspection

Throwaway feasibility code. See `RESULT.md` for the answer.

- `guest/proxy.py` — a TLS-intercepting HTTP CONNECT proxy: mints a leaf per host
  signed by a generated CA, terminates the client's TLS, re-originates upstream
  (verifying the origin properly), and relays while capturing the plaintext.
  **Negotiates ALPN upstream first** and offers the client only what upstream
  accepted — doing it the other way round silently breaks every HTTP/2 client,
  which is `RESULT.md` §3 item 1.
- `guest/s7.sh` — runs as root **inside a throwaway guest**: generates the CA,
  installs it into the system trust store and an NSS database, stands up an
  h2-capable nginx origin with its own CA, then drives curl (plain, `--http2`,
  `--pinnedpubkey`) through the proxy and benchmarks RSA vs EC leaf minting.
  It then installs **Firefox and Chromium** and drives each through the proxy —
  the browser arms of the pass mark. Firefox passes from its own profile NSS db.
  **Chromium refuses the minted leaf from `~/.pki/nssdb`** and accepts it from a
  **`CACertificates` managed policy**, which is `RESULT.md` §2.5. Every browser
  arm pairs a treatment with a control, because a rejected handshake and a
  request that never arrived look identical otherwise — and the policy arms rest
  on a control that removes the policy, not on a probe that guesses whether it
  was read.
  Never run it on a real machine — it installs a CA into the system trust store.
- `run-guest.sh` — the S4/S12 harness. No host root.
- `logs/` — `matrix-s7.jsonl`, the full serial log, `environment.txt`.

```sh
./run-guest.sh guest/s7.sh debian-12 2048 "guest/proxy.py:/usr/local/bin/proxy.py"
```

Never merged into product code.
