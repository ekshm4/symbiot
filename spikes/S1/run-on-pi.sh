#!/usr/bin/env bash
# Run the S1 spike on a Raspberry Pi 4 (arm64) over SSH.
# Usage: ./run-on-pi.sh <user@host> [seconds]
# Needs: out/s1-aarch64 (build with ./build.sh aarch64), ssh access, sudo on the Pi.
set -euo pipefail
cd "$(dirname "$0")"
HOST="${1:?usage: ./run-on-pi.sh <user@host> [seconds]}"
SECS="${2:-20}"
BIN=out/s1-aarch64
[ -s "$BIN" ] || { echo "missing $BIN - run ./build.sh aarch64 first"; exit 1; }

echo "== target facts"
ssh "$HOST" 'uname -a; grep PRETTY_NAME /etc/os-release;
  test -f /sys/kernel/btf/vmlinux && echo "BTF: present ($(stat -c%s /sys/kernel/btf/vmlinux) bytes)" || echo "BTF: MISSING"'

echo "== copying $BIN"
scp -q "$BIN" "$HOST:/tmp/s1"
ssh "$HOST" 'chmod +x /tmp/s1'

echo "== running (needs sudo on the Pi)"
mkdir -p logs
ssh -t "$HOST" "sudo /tmp/s1 --seconds $SECS --exercise" 2>&1 | tee "logs/pi-$(echo "$HOST" | tr -c 'A-Za-z0-9' '-').txt"

echo
echo "== paste the S1_SUMMARY line above into RESULT.md section 2"
echo "== if BTF was MISSING, that is the finding: record it against D-015"
