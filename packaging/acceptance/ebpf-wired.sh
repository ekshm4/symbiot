#!/usr/bin/env bash
# Is the Agent ACTUALLY capturing through the kernel probes?
#
# ebpf.sh proves the probes work. This proves symbiotd uses them: that the live
# capture module is the eBPF one rather than the /proc poller, and that events
# reach the tool API for processes the poller could not have seen at all.
#
# The decisive check is the short-lived one. `capture.rs`'s poller has a test
# asserting it MISSES /bin/true. If /bin/true shows up here, through the socket,
# the capture source really did change.
#
# Runs as root in a throwaway guest. Expects /root/symbiotd and /root/symbiot.
set -u
SOCK=/run/symbiot/symbiotd.sock
OUT=/root/wired.out
# Tee, so the summary counts the marks that were really printed rather than a
# tally kept in parallel with them — those two drift, and the tally is the one
# that gets believed.
exec > >(tee "$OUT") 2>&1
log() { echo "WIRED_LOG $*"; }
mark() { echo "WIRED_CHECK $(printf '%-4s' "$1") $2 — $3"; }

log "$(uname -r), $(. /etc/os-release 2>/dev/null; echo "$PRETTY_NAME")"
mount -t tracefs none /sys/kernel/tracing 2>/dev/null

# JSON-RPC over the Unix socket. Python is in every cloud image we use; nc is
# not, and the ones that have it disagree about -U.
rpc() {
  python3 - "$1" "$2" <<'PYEOF'
import json, socket, sys

# system.hello must be the first call on EVERY connection — this helper opens a
# fresh one per request, so the handshake goes with it rather than once at the
# top of the script.
def call(s, method, params, rid):
    s.sendall((json.dumps({"jsonrpc": "2.0", "id": rid,
                           "method": method, "params": params}) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        chunk = s.recv(1 << 20)
        if not chunk:
            break
        buf += chunk
    return buf.split(b"\n")[0].decode()

s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
s.settimeout(15)
try:
    s.connect("/run/symbiot/symbiotd.sock")
    hello = call(s, "system.hello", {"protocol": "1.0"}, 0)
    if '"error"' in hello:
        print(hello)
    else:
        print(call(s, sys.argv[1], json.loads(sys.argv[2]), 1))
except Exception as e:
    print(json.dumps({"error": str(e)}))
PYEOF
}

groupadd -f symbiot 2>/dev/null
mkdir -p /run/symbiot /var/lib/symbiot
/root/symbiotd &
AGENT=$!
for _ in $(seq 1 50); do [ -S "$SOCK" ] && break; sleep 0.2; done
if [ ! -S "$SOCK" ]; then
  mark no "the Agent starts and listens" "no socket after 10 s"
  echo 'WIRED_SUMMARY {"pass":0,"fail":1,"noted":0}'; sync; sleep 0.3
p=$(grep -c "WIRED_CHECK ok  " "$OUT" || true)
f=$(grep -c "WIRED_CHECK no  " "$OUT" || true)
n=$(grep -c "WIRED_CHECK note" "$OUT" || true)
echo "WIRED_SUMMARY {\"pass\":${p:-0},\"fail\":${f:-0},\"noted\":${n:-0}}"
echo WIRED_DONE; exit 1
fi
mark ok "the Agent starts and listens" "$SOCK"

# ------------------------------------------------- 1. which source is live
# system.modules is a TOOL (tools.call), but system.status already
# carries the module list, and it is the call the App makes.
mods=$(rpc system.status '{}')
log "modules $(echo "$mods" | cut -c1-300)"
if echo "$mods" | grep -q '"capture.ebpf_process"'; then
  if echo "$mods" | grep -q '"health":"degraded"'; then
    mark no "the live capture source is the kernel probes" "reported degraded"
  else
    mark ok "the live capture source is the kernel probes" "capture.ebpf_process, health ok"
  fi
else
  mark no "the live capture source is the kernel probes" \
       "$(echo "$mods" | cut -c1-200)"
fi

# The note must name the offsets this kernel reported, because that is the
# thing that differs between kernels and the thing that silently breaks.
echo "$mods" | grep -q 'offsets read from this kernel' \
  && mark ok "health states the offsets were read from this kernel" \
             "$(echo "$mods" | grep -o 'offsets read from this kernel[^"]*' | cut -c1-120)" \
  || mark no "health states the offsets were read from this kernel" "absent"

# ------------------------------------------------- 2. the poller's blind spot
for _ in $(seq 1 20); do /bin/true; done
/bin/echo symbiot-wired-marker arg-two >/dev/null
# Behaviour 3, through the whole pipeline: a known non-zero status and a kill.
/bin/sh -c 'exit 42'
/bin/sleep 30 & VICTIM=$!
sleep 0.3
kill -KILL $VICTIM 2>/dev/null
wait $VICTIM 2>/dev/null
log "spawned exit-42 and killed pid $VICTIM"
sleep 2

ev=$(rpc events.query '{"limit":1000}')
log "events $(echo "$ev" | cut -c1-240)"
python3 - "$ev" <<'PY'
import json, sys
def mark(k, what, detail): print(f"WIRED_CHECK {k:<4} {what} — {detail}")
try:
    r = json.loads(sys.argv[1]).get("result", {})
except Exception as e:
    mark("no", "events reach the tool API", f"unparseable: {e}"); raise SystemExit

# events.query answers with "items", per tool-api.md §3.
evs = r.get("items", [])
# Category "process" as well as type "start": the Agent emits its own
# agent/start event under module "runtime", and counting that as a capture
# event made this check fail for a reason that had nothing to do with capture.
starts = [e for e in evs
          if e.get("event", {}).get("type") == "start"
          and e.get("event", {}).get("category") == "process"]
mark("ok" if starts else "no", "process/start events reach the tool API",
     f"{len(starts)} of {len(evs)} events")

mods = {e.get("event", {}).get("module") for e in starts}
mark("ok" if mods == {"capture.ebpf_process"} else "no",
     "every start event is attributed to the eBPF module", str(sorted(m for m in mods if m)))

tru = [e for e in starts
       if (e.get("process", {}).get("executable") or "").endswith("/true")
       or e.get("process", {}).get("name") == "true"]
mark("ok" if len(tru) >= 15 else "no",
     "short-lived processes the /proc poller MISSES are captured",
     f"{len(tru)} of 20 /bin/true execs (the poller's own test asserts it sees 0)")

marker = [e for e in starts
          if "symbiot-wired-marker" in json.dumps(e.get("process", {}).get("args", []))]
mark("ok" if marker else "no", "start events carry argv",
     json.dumps(marker[0]["process"]["args"]) if marker else "no marker event")

lin = [e for e in starts if e.get("process", {}).get("lineage")]
mark("ok" if lin else "no", "start events carry lineage (behaviour 4)",
     " < ".join(lin[0]["process"]["lineage"]) if lin else "none carried lineage")

ends = [e for e in evs if e.get("event", {}).get("type") == "end"]
mark("ok" if ends else "no", "process/end events are produced too (behaviour 2)",
     f"{len(ends)} end events")

# Behaviour 3 reaching the tool API, not just the ring buffer.
coded = [e for e in ends if e.get("process", {}).get("exit_code") == 42]
mark("ok" if coded else "no", "an end event carries a real exit code (behaviour 3)",
     f"exit_code 42 found on {len(coded)} event(s)" if coded
     else "no event reported exit_code 42")

killed = [e for e in ends if e.get("process", {}).get("signal") == 9]
mark("ok" if killed else "no", "a killed process reports its signal (behaviour 3)",
     f"signal 9 on {len(killed)} event(s)" if killed else "no event reported signal 9")

# The outcome field must follow, or a consumer filtering on it sees the wrong set.
bad = [e for e in coded + killed
       if e.get("event", {}).get("outcome") != "failure"]
mark("ok" if coded and killed and not bad else "no",
     "event.outcome is failure for a bad exit and a kill",
     "both are failure" if coded and killed and not bad
     else f"{len(bad)} mismatched")
PY

kill $AGENT 2>/dev/null
wait $AGENT 2>/dev/null
code=$?
mark ok "the Agent stops on SIGTERM" "exit $code"

sync; sleep 0.3
p=$(grep -c "WIRED_CHECK ok  " "$OUT" || true)
f=$(grep -c "WIRED_CHECK no  " "$OUT" || true)
n=$(grep -c "WIRED_CHECK note" "$OUT" || true)
echo "WIRED_SUMMARY {\"pass\":${p:-0},\"fail\":${f:-0},\"noted\":${n:-0}}"
echo WIRED_DONE
