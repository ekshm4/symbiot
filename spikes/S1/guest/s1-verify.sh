#!/bin/bash
# S1 verification run, inside a throwaway guest, as root.
#
# This exists because S1's original guest harness lived in a session scratchpad
# and was never committed, so S1's RESULT.md could not be reproduced as it
# describes — a gap recorded as FEASIBILITY-SPIKES.md §3.1 item 32. The harness
# is now spikes/S4/run-guest.sh (copied here), and this script is the guest half.
#
# It re-runs the loader and prints the same S1_SUMMARY line the original did, so
# the recorded numbers can be compared against an independently committed path.
set -u
BIN=/usr/local/bin/s1
echo "S1V_LOG kernel $(uname -r)"
echo "S1V_LOG btf $( [ -f /sys/kernel/btf/vmlinux ] && stat -c%s /sys/kernel/btf/vmlinux || echo MISSING )"
[ -x "$BIN" ] || { echo "S1V_CHECK no  binary present — nothing at $BIN"; echo "S1V_DONE"; exit 1; }

# The original ran with --exercise so the probes see traffic they caused.
OUT=$("$BIN" --seconds 20 --exercise 2>&1)
echo "$OUT" | sed 's/^/S1V_OUT /'
SUM=$(echo "$OUT" | grep -o 'S1_SUMMARY {.*}' | tail -1)
echo "S1V_SUMMARY ${SUM:-none}"

# dmesg is where a verifier rejection would show up; S1's claim is that there is
# none on any kernel, so an empty result here is the point.
# S1's RESULT.md says "no BPF or verifier messages at all". That is too strong:
# a Debian 12 boot prints benign informational BPF lines ("Spectre V2: Enabling
# IBPB for BPF", "LSM support for eBPF active") that have nothing to do with the
# verifier. What the claim is actually about is a REJECTION, so separate the two.
ALL=$(dmesg 2>/dev/null | grep -i -c -E 'bpf|verifier' || true); ALL=${ALL:-0}
BAD=$(dmesg 2>/dev/null | grep -i -E 'verifier|bpf' | grep -i -c -E 'reject|invalid|error|fail|denied|refus' || true); BAD=${BAD:-0}
echo "S1V_LOG dmesg: ${ALL} line(s) mentioning bpf/verifier, of which ${BAD} indicate a rejection or error"
dmesg 2>/dev/null | grep -i -E 'bpf|verifier' | head -4 | sed 's/^/S1V_LOG   dmesg: /'
if [ "$BAD" = 0 ]; then
  echo "S1V_CHECK ok  no verifier rejection or BPF error in dmesg (${ALL} benign informational line(s))"
else
  echo "S1V_CHECK no  dmesg shows ${BAD} verifier rejection/error line(s)"
fi

if echo "$SUM" | grep -q '"pass":true'; then
  echo "S1V_CHECK ok  the loader reports pass=true"
else
  echo "S1V_CHECK no  the loader did not report pass=true"
fi
echo "S1V_DONE"
