# S10 — one-command install spike

Throwaway feasibility code. Answers one question: can Symbiot ship one-command installs
that leave nothing behind? See `RESULT.md`.

- `symbiotd/` — stub daemon (preflight, S1 probes, sd_notify watchdog, marker, event log)
  and the `symbiot` CLI (`status`, `doctor`, `uninstall-cleanup`); packaging metadata for
  `cargo-deb` and `cargo-generate-rpm` lives in its `Cargo.toml`
- `symbiotd-ebpf/`, `symbiotd-common/` — the S1 probes, unchanged
- `packaging/` — systemd unit, shared shell preflight, deb maintainer scripts, rpm scriptlets
- `test-preflight.sh` — behavior 2 including the abort path
- `logs/` — per-guest install timing, post-install state, leftover checks

Never merged into product code.
