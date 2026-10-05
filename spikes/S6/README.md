# S6 — SQLCipher pipeline budget spike

Throwaway feasibility code. Answers one question: can SQLCipher keep up with the
pipeline budget in `03-agent/03-event-pipeline/SECTION.md`? See `RESULT.md` for
the answer.

- `s6/` — generator, store, writer, readers and measurement in one binary
- `logs/` — raw output, one `S6_SUMMARY {...}` JSON line per run, plus
  `trace-200.tsv` (per-commit trace), `wal-growth.txt` and `environment.txt`.
  `matrix-cardinality-tmpfs.jsonl` and `matrix-cardinality-hdd.jsonl` are the
  §6 re-measurement of destination cardinality.

`--dest-pool N` / `--pid-pool N` bound how many **distinct** values the indexed
`dip`/`pid` columns take (`0` = unbounded, the original behaviour, so every
published figure still reproduces). They exist for `RESULT.md` §6, which found
that cardinality changes nothing measurable on tmpfs and that the HDD varies
**2.4× between identical runs** — so the headline 613 ev/s is one sample, not a
figure.

Needs no root: `bundled-sqlcipher` builds SQLCipher 4.5.7 from source against
the system OpenSSL. Build line is in `RESULT.md` → How to reproduce.

Never merged into product code.
