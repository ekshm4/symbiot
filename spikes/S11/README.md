# S11 — route probing without root abuse or long waits

Throwaway feasibility code. See `RESULT.md` for the answer.

- `guest/probe.py` — a traceroute-style prober in three socket flavours:
  `udp-recverr` (SOCK_DGRAM + `IP_RECVERR`, expected to need no capability),
  `icmp-dgram` (needs `net.ipv4.ping_group_range`) and `raw` (needs
  `CAP_NET_RAW`). Having all three is what settles the capability question S1
  left open.
- `guest/s11.sh` — runs as root **inside a throwaway guest**: builds a 5-router
  network-namespace chain with 20 destinations at hop depths 1–5, makes `r3` drop
  ICMP time-exceeded so there is a genuine silent hop, then probes from root and
  from an unprivileged user with every capability dropped. Never run it on a real
  machine.
- `run-guest.sh` — the S4/S12 harness. No host root.
- `logs/` — `matrix-s11.jsonl`, the full serial logs, and `environment.txt`.

```sh
./run-guest.sh guest/s11.sh debian-12 2048 "guest/probe.py:/usr/local/bin/probe.py"
```

Never merged into product code.
