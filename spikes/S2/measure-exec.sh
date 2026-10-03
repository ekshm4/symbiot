#!/usr/bin/env bash
# BPF cost of the process tracepoints, driven by a fork/exec loop.
set -u
cd "$(dirname "$0")"
sysctl -w kernel.bpf_stats_enabled=1 >/dev/null
./out/s2-x86_64 --phase idle --seconds 25 > /tmp/s2-exec.txt 2>&1 &
RUN=$!
sleep 3
echo "spawning processes for 10 s"
END=$((SECONDS+10)); N=0
while [ $SECONDS -lt $END ]; do /bin/true; N=$((N+1)); done
echo "spawned $N processes"
sleep 2
bpftool prog show -j 2>/dev/null | python3 ./bpfstats.py
wait $RUN
grep '^S2 ' /tmp/s2-exec.txt
sysctl -w kernel.bpf_stats_enabled=0 >/dev/null
