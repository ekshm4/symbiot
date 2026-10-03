# S12 — can root silently blind the Agent?

Throwaway feasibility code. See `RESULT.md` for the answer.

- `s12/`, `s12-ebpf/`, `s12-common/` — a minimal agent: the four S1 probes plus
  the self-protection checks from `03-agent/01-runtime/self-protection`
  behaviors 1–4 (file fingerprints, `TracerPid`, a probe-liveness sweep, and a
  clean-stop marker). Copied from the S1 spike and extended.
- `guest/s12.sh` — the attacks, run as root **inside a throwaway guest**: edit
  the config, replace the binary, ptrace, try to detach the probes, SIGSTOP,
  `kill -9`, then destroy the event log. Never run it on a real machine.
- `run-guest.sh` — the S4 harness, extended to carry extra files (the agent
  binary) into the guest. No host root.
- `logs/` — `matrix-s12.jsonl`, the full serial logs including every event the
  agent wrote, and `environment.txt`.

```sh
./build.sh
./run-guest.sh guest/s12.sh debian-12 2048 "out/s12-x86_64:/usr/local/bin/s12-agent"
```

Never merged into product code.
