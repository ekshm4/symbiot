# S4 — block what users expect to block

Throwaway feasibility code. Answers one question: can we block what users expect
to block? See `RESULT.md` for the answer.

- `guest/s4.sh` — the experiment. Runs as root **inside a throwaway guest**:
  nftables IP blocking (`reject` and `drop`), domain blocking via a set, and
  per-program blocking via cgroup v2 socket matching. Never run it on a real
  machine — it writes nftables rules and creates cgroups.
- `run-guest.sh` — boots a guest, runs a script in it as root, collects the
  serial output. **No host root**: a qcow2 overlay per run, an `xorriso` NoCloud
  seed, QEMU user-mode networking. Takes the guest script as an argument, so
  S11, S12 and any kernel-matrix re-run can share it. The equivalent harness for
  S1 and S10 was never committed, which is why this one is.
- `logs/` — `matrix-s4.jsonl` (one `S4_SUMMARY` per run, the evidence
  `RESULT.md` cites), the full serial logs, and `environment.txt`.

```sh
./run-guest.sh guest/s4.sh debian-12 2048     # kernel 6.1
./run-guest.sh guest/s4.sh ubuntu-2204 2048   # kernel 5.15, the D-015 floor
```

Never merged into product code.
