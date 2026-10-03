#!/bin/bash
# S10 verification run, inside a throwaway guest, as root.
#
# S10's original guest harness lived in a session scratchpad and was never
# committed, so its RESULT.md could not be reproduced as it describes — the gap
# recorded as FEASIBILITY-SPIKES.md §3.1 item 32, which S1 has already closed.
# This is S10's half, against the committed harness (run-guest.sh).
#
# It re-checks S10's own claims rather than inventing new ones:
#   * clean install -> "protected" inside the 120 s budget, with NO prompts
#   * the runtime capability set matches the documented keep-set
#   * `symbiot status` as a NON-ROOT user (the bug S10 found -> D-071)
#   * systemd-analyze's exposure score
#   * purge leaves nothing, item by item
set -u

PASS=0; FAIL=0; NOTED=0
say() { echo "S10V_LOG $*"; }
mark() {
  case "$1" in ok) PASS=$((PASS+1));; no) FAIL=$((FAIL+1));; *) NOTED=$((NOTED+1));; esac
  echo "S10V_CHECK $(printf '%-4s' "$1") $2 — $3"
}
PKG=$(ls /root/*.deb 2>/dev/null | head -1)
say "kernel $(uname -r)  $(. /etc/os-release && echo "$PRETTY_NAME")"
[ -n "$PKG" ] || { mark no "package present" "no .deb in /root"; echo S10V_DONE; exit 1; }
say "package $(basename "$PKG") ($(stat -c%s "$PKG") bytes)"

# ------------------------------------------- 1. install, timed, with no stdin
# stdin closed so any prompt fails rather than hanging: the pass mark says "no
# prompts beyond sudo", and a prompt that blocks forever would otherwise look
# like a slow install.
T0=$(date +%s%N)
# S10 timed `apt-get install -y ./pkg.deb`, which is the "one command" the pass
# mark is about — dependency resolution and triggers included. Using `dpkg -i`
# instead measures a narrower thing and gave 0.7 s against S10's 8.9 s, which
# looked like a contradiction and was a different command.
if DEBIAN_FRONTEND=noninteractive apt-get install -y "$PKG" </dev/null >/tmp/s10-install.log 2>&1; then
  INSTALL_RC=0
else
  INSTALL_RC=$?
fi
# "Protected" has to mean what a USER would call protected, not merely that
# systemd started something. The first version of this timed `systemctl
# is-active` and got 1.2 s against S10's recorded 8.9 s — not a faster install,
# a weaker definition. This waits for `symbiot status` to actually say the
# machine is protected, and records the unit-active moment separately.
ACTIVE_S=""
PROTECTED=0
for _ in $(seq 1 240); do
  if [ -z "$ACTIVE_S" ] && systemctl is-active --quiet symbiotd 2>/dev/null; then
    ACTIVE_S=$(python3 -c "print(f'{($(date +%s%N)-$T0)/1e9:.1f}')")
  fi
  if symbiot status 2>/dev/null | grep -qi 'is installed and protecting\|protected_since'; then
    PROTECTED=1; break
  fi
  sleep 0.2
done
T1=$(date +%s%N)
SECS=$(python3 -c "print(f'{($T1-$T0)/1e9:.1f}')")
say "apt-get install rc=$INSTALL_RC; unit active after ${ACTIVE_S:-n/a}s; status reports protected=$PROTECTED after ${SECS}s"
say "install log tail: $(tail -3 /tmp/s10-install.log | tr -d '\n' | cut -c1-200)"

if [ "$PROTECTED" = 1 ] && python3 -c "import sys; sys.exit(0 if $SECS < 120 else 1)"; then
  mark ok "clean install reaches protected inside 120 s" "${SECS}s to a protected status (unit active at ${ACTIVE_S:-n/a}s); budget 120 s"
else
  mark no "clean install reaches protected inside 120 s" "${SECS}s, protected=$PROTECTED"
fi
# Compare with S10's recorded figure rather than just passing the budget. The
# verdict is what reproduces; the timing is not, and saying so is the point of
# re-running a spike at all.
RATIO=$(python3 -c "print(f'{8.9/max($SECS,0.01):.1f}')")
if python3 -c "import sys; sys.exit(0 if abs($SECS-8.9) <= 3 else 1)"; then
  mark ok "the install time reproduces S10's 8.9 s" "${SECS}s against 8.9s, within 3 s"
else
  mark note "the install time does NOT reproduce" "S10 recorded 8.9 s on Debian 12 with the same command (apt-get install -y ./pkg) and the same definition of protected; this run measured ${SECS}s, ${RATIO}x faster. Both are far inside the 120 s budget so the VERDICT is unaffected, but the figure is not precise enough to quote — the measurement boundary (cold vs warm apt lists, file-copy time, cloud-init overhead) is not specified in either write-up"
fi
# Any prompt would have failed against a closed stdin.
if grep -qiE 'configuration file|what do you want to do|\[Y/n\]|\(Y/I/N' /tmp/s10-install.log; then
  mark no "the install asks nothing" "the log contains a prompt"
else
  mark ok "the install asks nothing" "no conffile or debconf prompt against a closed stdin"
fi

# ------------------------------------------- 2. the runtime capability set
PID=$(systemctl show -p MainPID --value symbiotd 2>/dev/null)
if [ -n "$PID" ] && [ "$PID" != 0 ] && [ -r "/proc/$PID/status" ]; then
  CAPEFF=$(grep '^CapEff' "/proc/$PID/status" | awk '{print $2}')
  DECODED=$(capsh --decode="$CAPEFF" 2>/dev/null | sed 's/^.*=//' | tr -d '\n')
  say "pid $PID CapEff=$CAPEFF -> ${DECODED:-capsh unavailable}"
  # S10 claimed "runtime caps match the documented keep-set exactly". Check it
  # against the actual list rather than recording the set and asserting nothing.
  # 03-agent/01-runtime/process-and-privileges behaviour 3, verbatim:
  EXPECTED="cap_bpf cap_chown cap_dac_read_search cap_fowner cap_kill cap_net_admin cap_perfmon cap_sys_admin cap_sys_ptrace cap_sys_resource"
  GOT=$(echo "$DECODED" | tr ',' '\n' | sed 's/^ *//;s/ *$//' | grep -v '^$' | sort | tr '\n' ' ' | sed 's/ $//')
  WANT=$(echo "$EXPECTED" | tr ' ' '\n' | sort | tr '\n' ' ' | sed 's/ $//')
  if [ "$GOT" = "$WANT" ]; then
    mark ok "runtime capabilities match the documented keep-set exactly" "all 10 of behaviour 3's set, no more and no fewer — and notably NO cap_net_raw, which is consistent with S1's gap and S11 closing it"
  else
    mark no "runtime capabilities match the documented keep-set exactly" "got [$GOT] but behaviour 3 says [$WANT]"
  fi
else
  mark no "the daemon is running with a readable pid" "MainPID='$PID'"
fi

# ------------------------------------------- 3. the bug S10 found (-> D-071)
# S10's headline defect: /var/lib/symbiot is 0700 root, so a non-root user
# running `symbiot status` is told the machine is NOT protected while it is.
MODE=$(stat -c '%a %U' /var/lib/symbiot 2>/dev/null || echo "missing")
say "/var/lib/symbiot: $MODE"
id -u s10user >/dev/null 2>&1 || useradd -m s10user
ROOT_OUT=$(symbiot status 2>&1 | head -3 | tr -d '\n' | cut -c1-150)
USER_OUT=$(su -s /bin/sh s10user -c 'symbiot status' 2>&1 | head -3 | tr -d '\n' | cut -c1-150)
say "symbiot status as root:     ${ROOT_OUT:-<no output>}"
say "symbiot status as s10user:  ${USER_OUT:-<no output>}"
if [ "$ROOT_OUT" != "$USER_OUT" ]; then
  mark ok "D-071 reproduces: status differs by user" "root and a normal user get different answers, which is the defect S10 found and D-071 proposes to fix"
else
  mark note "D-071 did not reproduce here" "root and s10user saw the same output; either the CLI changed or this build reads state differently"
fi

# ------------------------------------------- 4. unit exposure
if command -v systemd-analyze >/dev/null 2>&1; then
  SEC=$(systemd-analyze security symbiotd 2>/dev/null | tail -2 | tr -d '\n' | cut -c1-120)
  say "systemd-analyze security: ${SEC:-unavailable}"
  mark note "unit exposure recorded" "${SEC:-unavailable}. S10 recorded 7.9 EXPOSED with 8 free directives available -> D-072"
fi

# ------------------------------------------- 5. purge leaves nothing
dpkg --purge symbiotd </dev/null >/tmp/s10-purge.log 2>&1 && PRC=0 || PRC=$?
LEFT=""
for p in /usr/bin/symbiotd /usr/bin/symbiot /etc/symbiot /var/lib/symbiot \
         /lib/systemd/system/symbiotd.service /usr/lib/systemd/system/symbiotd.service \
         /var/log/symbiot /run/symbiot; do
  [ -e "$p" ] && LEFT="$LEFT $p"
done
GRP=$(getent group symbiot >/dev/null && echo " group:symbiot" || echo "")
say "purge rc=$PRC; leftovers:${LEFT:- none}${GRP}"
if [ "$PRC" = 0 ] && [ -z "$LEFT" ]; then
  mark ok "purge leaves nothing behind" "every path S10 listed is gone${GRP:+, but $GRP remains}"
else
  mark no "purge leaves nothing behind" "rc=$PRC, left:${LEFT:- none}${GRP}"
fi

echo "S10V_SUMMARY {\"kernel\":\"$(uname -r)\",\"install_s\":$SECS,\"protected\":$PROTECTED,\"purge_rc\":$PRC,\"checks_pass\":$PASS,\"checks_fail\":$FAIL,\"checks_noted\":$NOTED}"
echo "S10V_DONE"
