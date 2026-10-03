#!/bin/bash
# S12 — can an attacker with root silently blind the Agent?
#
# Runs as root INSIDE a throwaway guest. Attacks the agent built from
# ../s12 and checks, for each attack, whether a trace was left.
#
# Spike row: 10-discovery/FEASIBILITY-SPIKES.md §2, S12
#   Method:    unload a probe, kill the daemon, edit the config (`self_tamper`)
#   Pass mark: each one leaves a visible trace (health strip, `unclean_stop`)
#   If it fails: document the limit in trust/SECURITY-OVERVIEW.md. Never a
#               launch blocker by itself.
#
# "Visible trace" here means a line in the agent's event log. If an attack
# produces no line, the Agent was blinded by it — which is the answer the trust
# documents need, stated plainly rather than hoped for.
set -u

AGENT=/usr/local/bin/s12-agent
EVENTS=/var/log/symbiot-s12-events.jsonl
CONFIG=/etc/symbiot/symbiotd.toml
PASS=0; FAIL=0; NOTED=0
say() { echo "S12_LOG $*"; }
mark() {
  case "$1" in
    ok) PASS=$((PASS+1));;
    no) FAIL=$((FAIL+1));;
    *)  NOTED=$((NOTED+1));;
  esac
  echo "S12_CHECK $(printf '%-4s' "$1") $2 — $3"
}

mkdir -p /etc/symbiot /var/lib/symbiot /var/log
printf 'nickname = "s12"\n[capture]\nrate_limit_eps = 5000\n' > "$CONFIG"
say "kernel $(uname -r)"
say "agent $([ -x "$AGENT" ] && echo present || echo MISSING)"
[ -x "$AGENT" ] || { mark no "agent present" "nothing at $AGENT"; echo "S12_DONE"; exit 1; }

# Count matching event lines written since a byte offset, so each attack is
# judged only on what it produced.
offset() { [ -f "$EVENTS" ] && wc -c < "$EVENTS" || echo 0; }
since() { # since <offset> <grep-pattern>
  [ -f "$EVENTS" ] || { echo 0; return; }
  tail -c "+$(( $1 + 1 ))" "$EVENTS" 2>/dev/null | grep -c -- "$2" || true
}

start_agent() { # start_agent <seconds>
  "$AGENT" --seconds "${1:-60}" --verify-ms 2000 >/tmp/s12-agent.out 2>&1 &
  AGENT_PID=$!
  for _ in $(seq 1 100); do
    grep -q S12_READY /tmp/s12-agent.out 2>/dev/null && break
    sleep 0.1
  done
  PROG_IDS=$(sed -n 's/.*ids=\[\(.*\)\].*/\1/p' /tmp/s12-agent.out | tail -1)
  say "agent started pid=$AGENT_PID bpf program ids=[${PROG_IDS:-none}]"
}

: > "$EVENTS"
rm -f /var/lib/symbiot/clean-stop

# ---------------------------------------------- A. a first, clean start/stop
start_agent 120
sleep 1
O=$(offset)
kill -TERM "$AGENT_PID"; wait "$AGENT_PID" 2>/dev/null
if [ "$(since 0 unclean_stop)" -ge 1 ]; then
  mark ok "first start is reported as unclean" "no marker existed, and the agent said so (this is the expected cold-start case)"
else
  mark no "first start is reported as unclean" "no unclean_stop on a start with no marker"
fi
[ -f /var/lib/symbiot/clean-stop ] \
  && mark ok "an orderly stop leaves a marker" "SIGTERM wrote the clean-stop marker" \
  || mark no "an orderly stop leaves a marker" "no marker after SIGTERM"

# --------------------------------------- B. edit the config (behavior 1)
start_agent 120
sleep 1
O=$(offset)
say "attack: appending to $CONFIG as root"
echo 'rate_limit_eps = 1' >> "$CONFIG"
sleep 2
N=$(since "$O" self_tamper)
if [ "$N" -ge 1 ]; then
  mark ok "editing the config leaves a trace" "$N self_tamper event(s)"
else
  mark no "editing the config leaves a trace" "no self_tamper event after a root write to the config"
fi
# Does the trace name the actor, as behavior 1 requires?
if tail -c "+$(( O + 1 ))" "$EVENTS" | grep -q 'actor: pid'; then
  mark ok "the trace names the acting process" "behavior 1's 'with the acting process' is satisfiable"
else
  A=$(tail -c "+$(( O + 1 ))" "$EVENTS" | sed -n 's/.*actor: \([^"]*\).*/\1/p' | head -1)
  mark note "the trace names the acting process" "it does NOT: '${A:-none}'. Polling sees the change, not the writer — behavior 1 needs fanotify or an eBPF hook"
fi

# --------------------------------------- C. overwrite the binary (behavior 1)
O=$(offset)
cp "$AGENT" /tmp/s12-agent.bak
say "attack: in-place append to the RUNNING binary $AGENT"
INPLACE_ERR=$(sh -c "printf '\\0' >> '$AGENT'" 2>&1)
if [ -z "$INPLACE_ERR" ]; then
  INPLACE="succeeded (no ETXTBSY protection)"
else
  INPLACE="refused: $(echo "$INPLACE_ERR" | tr -d '\n' | cut -c1-90)"
fi
# Confirm with the syscall's own errno rather than a shell message.
PYERR=$(python3 -c "
import sys
try:
    open('$AGENT','ab').write(b'\\0'); print('opened for append')
except OSError as e:
    print(f'{e.__class__.__name__}: errno {e.errno} {e.strerror}')" 2>&1)
say "  in-place append via python: $PYERR"
say "  in-place write $INPLACE"
mark note "a running binary cannot be modified in place" "$INPLACE — the kernel's ETXTBSY is the first line of defence here, not anything Symbiot does"
say "attack: unlink-and-replace $AGENT (what an attacker would actually do)"
rm -f "$AGENT" && cp /tmp/s12-agent.bak "$AGENT" && chmod 755 "$AGENT"
sleep 2
[ "$(since "$O" self_tamper)" -ge 1 ] \
  && mark ok "replacing the binary leaves a trace" "self_tamper emitted after unlink-and-replace" \
  || mark no "replacing the binary leaves a trace" "no event after the binary was unlinked and replaced under the running process"

# --------------------------------------- D. ptrace attach (behavior 2)
O=$(offset)
say "attack: PTRACE_ATTACH to pid $AGENT_PID"
python3 - "$AGENT_PID" <<'PY'
import ctypes, sys, time
libc = ctypes.CDLL("libc.so.6", use_errno=True)
pid = int(sys.argv[1])
PTRACE_ATTACH, PTRACE_DETACH = 16, 17
r = libc.ptrace(PTRACE_ATTACH, pid, None, None)
print(f"  ptrace attach rc={r} errno={ctypes.get_errno()}")
time.sleep(3)
libc.ptrace(PTRACE_DETACH, pid, None, None)
PY
sleep 2
DIRECT=$(since "$O" 'ptrace attach')
INDIRECT=$(since "$O" loop_gap)
say "  after ptrace: direct self_tamper events=$DIRECT, loop_gap events=$INDIRECT"
if [ "$DIRECT" -ge 1 ]; then
  mark ok "a ptrace attach leaves a trace" "the agent named its tracer"
elif [ "$INDIRECT" -ge 1 ]; then
  mark note "a ptrace attach is only visible as a gap" "PTRACE_ATTACH STOPS the target, so a check running inside the traced process cannot observe its own TracerPid — it was frozen. It shows up only as $INDIRECT unexplained gap(s) in its own loop. Behavior 2 is NOT implementable from inside the traced process; it needs an external watcher or an eBPF hook on ptrace."
else
  mark no "a ptrace attach leaves a trace" "nothing at all, direct or indirect"
fi

# ------------------------- E. can root detach the probes without killing us?
O=$(offset)
say "attack: trying to remove the agent's eBPF programs as root (ids ${PROG_IDS:-none})"
DETACH_NOTE="no tool tried"
if command -v bpftool >/dev/null 2>&1; then
  say "bpftool present: $(bpftool version 2>&1 | head -1)"
  say "  bpftool link list: $(bpftool link list 2>&1 | tr '\n' ' ' | cut -c1-160)"
  for id in $(echo "${PROG_IDS:-}" | tr -d ' ' | tr ',' ' '); do
    o1=$(bpftool prog detach id "$id" 2>&1 | head -1)
    say "  bpftool prog detach id $id -> ${o1:-no output}"
  done
  # Links are the modern attachment; detaching one from outside is the real test.
  for lid in $(bpftool link list 2>/dev/null | sed -n 's/^\([0-9]*\):.*/\1/p'); do
    o2=$(bpftool link detach id "$lid" 2>&1 | head -1)
    say "  bpftool link detach id $lid -> ${o2:-no output}"
    DETACH_NOTE="link detach: ${o2:-detached}"
  done
  DETACH_NOTE="${DETACH_NOTE:-prog detach refused; no links listed}"
else
  DETACH_NOTE="bpftool not installed in this image"
  say "  $DETACH_NOTE"
fi
# The tracefs route: removing the event the tracepoint hangs off.
if [ -d /sys/kernel/tracing ]; then
  before=$(cat /sys/kernel/tracing/events/sched/sched_process_exec/enable 2>/dev/null || echo "?")
  echo 0 > /sys/kernel/tracing/events/sched/sched_process_exec/enable 2>/dev/null
  after=$(cat /sys/kernel/tracing/events/sched/sched_process_exec/enable 2>/dev/null || echo "?")
  say "  tracefs sched_process_exec enable: $before -> $after"
fi
sleep 3
STILL=$(grep -c S12_READY /tmp/s12-agent.out || true)
if kill -0 "$AGENT_PID" 2>/dev/null; then
  if [ "$(since "$O" 'no longer loaded')" -ge 1 ]; then
    mark ok "a detached probe is noticed" "the agent reported its programs missing"
  else
    mark note "root could not detach the probes" "the agent is still running with its programs loaded. $DETACH_NOTE. A BPF link held by a live process is not removable from outside — root has to kill the process, which IS visible (check F)"
  fi
else
  mark no "a detached probe is noticed" "the agent died instead of reporting"
fi

# ------------------------- F. SIGSTOP: the quiet attack nothing specs
O=$(offset)
say "attack: SIGSTOP for 4 s, generating events the whole time"
kill -STOP "$AGENT_PID"
for i in 1 2 3 4 5 6 7 8; do /bin/true; (echo >/dev/tcp/127.0.0.1/22) 2>/dev/null || true; sleep 0.4; done
kill -CONT "$AGENT_PID"
sleep 3
GAPS=$(since "$O" loop_gap)
if [ "$GAPS" -ge 1 ]; then
  mark ok "being stopped leaves a trace" "the agent noticed a $GAPS-gap in its own loop after SIGCONT"
else
  mark no "being stopped leaves a trace" "SIGSTOP for 4 s produced NO event — events in that window are lost with nothing to show it"
fi

# --------------------------------------- G. kill -9 (behavior 4)
O=$(offset)
say "attack: kill -9 $AGENT_PID"
kill -9 "$AGENT_PID" 2>/dev/null; wait "$AGENT_PID" 2>/dev/null
[ -f /var/lib/symbiot/clean-stop ] \
  && mark no "kill -9 leaves no clean marker" "the marker survived a SIGKILL, so the next start will look clean" \
  || mark ok "kill -9 leaves no clean marker" "no marker, so the next start must report unclean_stop"
sleep 1
O2=$(offset)
start_agent 30
sleep 1
[ "$(since "$O2" unclean_stop)" -ge 1 ] \
  && mark ok "a killed agent is reported on next start" "agent/start tagged unclean_stop (behavior 4)" \
  || mark no "a killed agent is reported on next start" "the restart did not report unclean_stop"
kill -TERM "$AGENT_PID" 2>/dev/null; wait "$AGENT_PID" 2>/dev/null

# Dump the raw event log to the console BEFORE the next attack destroys it, so
# the committed serial log carries the evidence and not just the verdicts.
say "--- raw event log, $(wc -l < "$EVENTS") lines ---"
while IFS= read -r l; do echo "S12_EVENT $l"; done < "$EVENTS"
say "--- end raw event log ---"

# --------------------------------------- H. delete the evidence
O=$(offset)
say "attack: truncating the event log itself"
LINES_BEFORE=$(wc -l < "$EVENTS")
: > "$EVENTS"
sleep 1
mark note "the event log is destroyable" "root truncated $LINES_BEFORE lines of events with no record anywhere. Local-only storage cannot survive local root; this is the limit the trust docs must state"

echo "S12_SUMMARY {\"kernel\":\"$(uname -r)\",\"checks_pass\":$PASS,\"checks_fail\":$FAIL,\"checks_noted\":$NOTED,\"bpftool\":\"$(command -v bpftool >/dev/null && echo yes || echo no)\",\"detach_note\":\"$(echo "$DETACH_NOTE" | tr -d '"' | cut -c1-120)\"}"
echo "S12_DONE"
