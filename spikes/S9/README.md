# S9 — isolation forest on a Pi

Throwaway feasibility code. See `RESULT.md` for the answer.

- `s9/` — an isolation forest in Rust with no dependencies: training at the
  specced `trees=200, sample_size=256`, scoring, and a benchmark against each
  line of the `03-agent/11-ml-engine/SECTION.md` budget. Rust because the
  question is whether the *Agent's* implementation fits a Pi; a sklearn number
  would say nothing about the daemon.
- `logs/` — `matrix-s9.jsonl` (one `S9_SUMMARY` per tree count),
  `run-default.txt`, `environment.txt`.

```sh
cd s9 && cargo build --release && cd ..
nice -n 19 taskset -c 0 ./s9/target/release/s9

./build-aarch64.sh        # out/s9-aarch64 for a Pi 4 — CROSS-COMPILED, NEVER RUN
```

Two things the specs do not define and this spike had to invent: the **feature
vector** (`11-ml-engine` never enumerates one, yet the budget and the "below
−0.50" criterion both depend on it) and the **fixtures** (`tools/fixtures/` does
not exist, so `labeling_gate` and `sysupd_exfil` are generated from their
descriptions). Both are flagged in `RESULT.md` §4.

Never merged into product code.
