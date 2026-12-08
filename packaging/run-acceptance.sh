#!/usr/bin/env bash
# Run a script inside a throwaway VM. NO HOST ROOT: a qcow2 overlay per run, a
# NoCloud seed ISO built with xorriso, QEMU user-mode networking, serial console
# for output. Inside the guest we ARE root, which is what makes the increment 0
# acceptance test runnable on a machine where sudo is unavailable.
#
# Derived from spikes/S4/run-guest.sh, which S1 and S10 lost to a session
# scratchpad once — so this one is committed.
# Boot a throwaway guest, run a script in it as root, collect the serial output.
#
# This exists because the equivalent harness for S1 and S10 was written in a
# session scratchpad and never committed, so those results cannot be reproduced
# as their RESULT.md files describe. This one is committed and takes the guest
# script as an argument, so S4, S11, S12 and any kernel-matrix re-run can share
# it.
#
# Needs no root on the host:
#   * a qcow2 overlay per run, so the cached base image is never written to
#   * a NoCloud seed ISO built with xorriso (no cloud-localds, no loop mount)
#   * QEMU user-mode networking, so no bridge or tap device is needed
#   * the guest runs the script as root, which is where the privilege lives
#
# Usage: ./run-guest.sh <guest-script> [image] [mem-mb] [extra-file:dest ...]
#   image: debian-12 (default) | ubuntu-2204 | fedora
#   extra: local-path:/path/in/guest — shipped in the seed as base64 and made
#          executable. S12 uses it to carry the built agent binary in.
#
# Same harness as spikes/S4/run-guest.sh, extended to carry extra files. Each
# spike branch is standalone, so it is copied rather than shared.
set -euo pipefail

HERE="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="${1:?usage: run-acceptance.sh <guest-script> [image] [mem-mb] [src:dst ...]}"
IMAGE="${2:-debian-12}"
MEM="${3:-2048}"
shift 3 2>/dev/null || shift $# ; EXTRA=("$@")
CACHE="$HOME/.cache/symbiot-s1-vms"
WORK="$(mktemp -d /tmp/symbiot-guest-XXXXXX)"
NAME="$(basename "$SCRIPT" .sh)-$IMAGE"
LOG="$HERE/logs/guest-$NAME.log"
QERR="$WORK/qemu.err"
mkdir -p "$HERE/logs"

case "$IMAGE" in
  debian-12)   BASE="$CACHE/debian-12.qcow2" ;;
  ubuntu-2204) BASE="$CACHE/ubuntu-2204.img" ;;
  # The spec's acceptance VM (20-increments/inc-0 "Done when").
  ubuntu-2404) BASE="$CACHE/ubuntu-2404.img" ;;
  fedora)      BASE="$CACHE/fedora.qcow2" ;;
  *) echo "unknown image: $IMAGE" >&2; exit 2 ;;
esac
[ -f "$BASE" ] || { echo "missing base image $BASE" >&2; exit 2; }
[ -f "$SCRIPT" ] || { echo "missing guest script $SCRIPT" >&2; exit 2; }

cleanup() {
  [ -n "${QPID:-}" ] && kill "$QPID" 2>/dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT

echo "[harness] overlay on $(basename "$BASE"), $MEM MB, script $(basename "$SCRIPT")"
FMT=$(qemu-img info --output=json "$BASE" \
  | python3 -c 'import json,sys; print(json.load(sys.stdin)["format"])')
# Give the overlay room. A cloud image's root filesystem is sized for the
# image, not for the work: installing the package plus the handful of apt
# packages the guest script needs filled Ubuntu 22.04's disk and dpkg failed
# with "No space left on device", which reads exactly like a packaging bug.
# The overlay is sparse, so the space costs nothing until used, and cloud-init's
# growpart expands the root filesystem to the new size on boot.
qemu-img create -q -f qcow2 -F "$FMT" -b "$BASE" "$WORK/disk.qcow2" "${GUEST_DISK:-8G}"

# cloud-init: write the script, run it, print a sentinel, power off. Output goes
# to the serial console, which is the only channel we need — no SSH, no keys.
mkdir -p "$WORK/seed"
cat > "$WORK/seed/meta-data" <<EOF
instance-id: symbiot-$(date +%s)-$RANDOM
local-hostname: symbiot-guest
EOF
{
  echo "#cloud-config"
  echo "write_files:"
  echo "  - path: /root/guest.sh"
  echo "    permissions: '0755'"
  echo "    encoding: b64"
  echo "    content: $(base64 -w0 "$SCRIPT")"
  for spec in ${EXTRA[@]+"${EXTRA[@]}"}; do
    src="${spec%%:*}"; dst="${spec#*:}"
    [ -f "$src" ] || { echo "missing extra file $src" >&2; exit 2; }
    echo "  - path: $dst"
    echo "    permissions: '0755'"
    echo "    encoding: b64"
    echo "    content: $(base64 -w0 "$src")"
  done
  echo "runcmd:"
  # nftables and the dummy module are not guaranteed in a cloud image. Try to
  # install, but never let a failure stop the run: the guest script reports what
  # it could not do, which is more useful than an empty log.
  # apt is OPT-IN, via GUEST_APT=1. These packages exist for the scripts that
  # need nftables or a container; a probe run needs none of them. Paying for an
  # apt update plus three packages makes every run depend on network speed and
  # on how busy the host is: with the host compiling, a guest spent its entire
  # budget here and produced NO output at all, which is indistinguishable from
  # a guest that never booted.
  if [ "${GUEST_APT:-0}" = "1" ]; then
    echo "  - [ sh, -c, 'apt-get update -qq || true' ]"
    echo "  - [ sh, -c, 'apt-get install -y -qq ca-certificates nftables systemd-container || true' ]"
  fi
  echo "  - [ sh, -c, '/root/guest.sh 2>&1 | tee /root/guest.out' ]"
  echo "  - [ sh, -c, 'echo GUEST_HARNESS_COMPLETE' ]"
  echo "power_state:"
  echo "  mode: poweroff"
  echo "  timeout: 10"
  echo "  condition: true"
} > "$WORK/seed/user-data"

xorriso -as mkisofs -quiet -output "$WORK/seed.iso" -volid cidata -joliet -rock \
  "$WORK/seed/user-data" "$WORK/seed/meta-data"

# Truncate explicitly: the sentinel search below must never match output left by
# a previous run, or it kills the guest mid-boot and reports a mystery.
: > "$LOG"

echo "[harness] booting (serial -> $LOG)"
qemu-system-x86_64 \
  -machine accel=kvm -cpu host -smp 2 -m "$MEM" \
  -drive file="$WORK/disk.qcow2",if=virtio,cache=unsafe \
  -drive file="$WORK/seed.iso",if=virtio,media=cdrom,readonly=on \
  -netdev user,id=n0 -device virtio-net-pci,netdev=n0 \
  -nographic -serial "file:$LOG" -display none -no-reboot \
  >/dev/null 2>"$QERR" &
QPID=$!

# cloud-init does not reach runcmd for the better part of a minute, so give the
# boot a floor before believing any sentinel, and report QEMU's own death rather
# than swallowing it.
# Wall-clock budget. Two browser installs made the guest's own work ~600 s, but
# wall time is not guest time: with another VM resident on this host the guest
# got ~25% of real time and 1800 s expired with it still installing firefox, at
# 253 s of guest clock and only 1 min of CPU used. So the budget is tunable --
# raise it when the host is busy rather than editing this file.
START=$(date +%s)
DEADLINE=$(( START + ${GUEST_DEADLINE:-2400} ))
REASON=""
while :; do
  if ! kill -0 "$QPID" 2>/dev/null; then REASON="qemu exited on its own"; break; fi
  if [ $(( $(date +%s) - START )) -gt 20 ] &&
     grep -qE 'GUEST_HARNESS_COMPLETE|[A-Z][A-Z_]*_DONE' "$LOG" 2>/dev/null; then
    REASON="sentinel seen"; sleep 3; break
  fi
  if [ "$(date +%s)" -gt "$DEADLINE" ]; then REASON="TIMEOUT after ${GUEST_DEADLINE:-2400} s"; break; fi
  sleep 2
done
kill "$QPID" 2>/dev/null || true
wait "$QPID" 2>/dev/null || true

echo "[harness] guest finished ($REASON); $(wc -l < "$LOG") lines of serial output"
if [ -s "$QERR" ]; then echo "[harness] qemu stderr:"; sed 's/^/  /' "$QERR"; fi
echo

# Any <PREFIX>_CHECK/_LOG/_SUMMARY/_DONE is extracted, rather than a list of
# known prefixes. A hardcoded list meant a guest script whose prefix was not on
# it ran fine and reported nothing, which looks identical to a guest that never
# ran. A new acceptance script should not need this file edited to be heard.
#
# The serial log prefixes every line with "[   73.6] cloud-init[505]: " and ends
# lines with CR, so an anchored ^S4_ never matches. Strip both, then extract.
if ! sed 's/\r$//; s/\x1b\[[0-9;]*m//g' "$LOG" | grep -oE '[A-Z][A-Z_]*_(CHECK|SUMMARY|LOG|DONE).*'; then
  echo "[harness] no ACCEPT_ lines in the log. Last 25 lines:"
  sed 's/\r$//; s/\x1b\[[0-9;]*m//g' "$LOG" | tail -25
  exit 1
fi
