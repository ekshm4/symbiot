# S2 — capture budget spike

Throwaway feasibility code. Answers one question: can the capture layer stay inside the
budget in `03-agent/02-capture-core/SECTION.md`? See `RESULT.md` for the answer.

- `s2-ebpf/` — the S1 probes plus per-CPU token buckets and drop counters
- `s2-common/` — the record, counters and config shared with the loader
- `s2/` — loader, load generator and measurement in one binary
- `measure-bpf-stats.sh`, `measure-exec.sh`, `bpfstats.py` — exact per-program BPF CPU
  via `kernel.bpf_stats_enabled` and `bpftool`
- `logs/` — raw output, one `S2 {...}` JSON line per run

Never merged into product code.
