# S6 — SQLCipher pipeline budget spike

Throwaway feasibility code. Answers one question: can SQLCipher keep up with the
pipeline budget in `03-agent/03-event-pipeline/SECTION.md`? See `RESULT.md` for
the answer.

- `s6/` — generator, store, writer, readers and measurement in one binary
- `logs/` — raw output, one `S6_SUMMARY {...}` JSON line per run, plus
  `trace-200.tsv` (per-commit trace), `wal-growth.txt` and `environment.txt`

Needs no root: `bundled-sqlcipher` builds SQLCipher 4.5.7 from source against
the system OpenSSL. Build line is in `RESULT.md` → How to reproduce.

Never merged into product code.
