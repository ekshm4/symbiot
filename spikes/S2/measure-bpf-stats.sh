#!/usr/bin/env bash
# Measure per-program BPF CPU time with the kernel's own counters
# (kernel.bpf_stats_enabled), which is exact where A/B subtraction is noisy.
# Usage: sudo ./measure-bpf-stats.sh <rate> [extra s2 args...]
set -u
cd "$(dirname "$0")"
RATE="${1:-50000}"; shift || true
sysctl -w kernel.bpf_stats_enabled=1 >/dev/null
./out/s2-x86_64 --phase flood --rate "$RATE" "$@" > /tmp/s2-run.txt 2>&1 &
RUN=$!
sleep 17   # flood is 10 s, window is 20 s: read while the programs still exist
bpftool prog show -j 2>/dev/null | python3 ./bpfstats.py
wait $RUN
grep '^S2 ' /tmp/s2-run.txt
sysctl -w kernel.bpf_stats_enabled=0 >/dev/null
