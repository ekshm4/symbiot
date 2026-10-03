#!/bin/bash
# S4 — Can we block what users expect to block?
#
# Runs as root INSIDE a throwaway guest. Never run this on a real machine: it
# writes nftables rules in the `inet symbiot_s4` table and creates cgroups.
#
# Spike row: 10-discovery/FEASIBILITY-SPIKES.md §2, S4
#   Method:    nftables set blocking by IP and by domain; check whether a
#              per-program block is practical (cgroup v2 socket matching)
#   Pass mark: IP/domain block applies in < 1 s and can be undone.
#              The per-program answer is written down.
#
# Targets are inside the guest (a threaded HTTP server on a dummy interface).
# The §1 rules forbid third-party hosts, and block latency is kernel behaviour
# that needs no internet.
#
# MEASUREMENT NOTE, learned the hard way. The first version of this probed with a
# 400 ms socket timeout and reported "apply 418 ms" for everything — which was
# just the timeout, not the rule. Two consequences, both handled below:
#   * a probe must distinguish REFUSED (fast, ECONNREFUSED) from TIMEOUT
#     (silent drop), because that difference is user-visible: a drop makes an
#     app hang, a reject makes it fail immediately
#   * `nft` is synchronous — the rule is live when the command returns — so the
#     honest apply figure is the command's own duration, cross-checked against
#     the first observed refusal
set -u

OUT=/tmp/s4-out
mkdir -p "$OUT"
PASS=0; FAIL=0
say() { echo "S4_LOG $*"; }
mark() {
  if [ "$1" = ok ]; then PASS=$((PASS+1)); else FAIL=$((FAIL+1)); fi
  echo "S4_CHECK $(printf '%-4s' "$1") $2 — $3"
}

say "kernel $(uname -r)  nft $(nft --version 2>/dev/null | head -1)"

# --------------------------------------------------------------- the targets
# The control address lives on its OWN subnet and interface, deliberately.
# With both addresses in one /24, a connection to the control picks the blocked
# address as its SOURCE (it is the primary address on that interface), so the
# server's SYN-ACK is addressed to the blocked address and the reject rule kills
# the reply — the control times out and a perfectly specific rule looks broad.
# That cost two runs to find. Separate subnets give the control its own source.
ip link add dummy0 type dummy 2>/dev/null
ip addr add 10.99.0.1/24 dev dummy0 2>/dev/null
ip link set dummy0 up
ip link add dummy1 type dummy 2>/dev/null
ip addr add 10.98.0.1/24 dev dummy1 2>/dev/null
ip link set dummy1 up
ip link set lo up
TARGET=10.99.0.1
CONTROL=10.98.0.1

cat > /root/server.py <<'PYSRV'
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
class H(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200); self.end_headers(); self.wfile.write(b"s4")
    def log_message(self, *a): pass
srv = ThreadingHTTPServer(("0.0.0.0", 8080), H)
srv.daemon_threads = True
srv.serve_forever()
PYSRV

HTTPD=0
# Wait for the listener rather than sleeping a guess: on the Ubuntu 22.04 image
# 0.7 s was not enough and the baseline probes fired into a socket that did not
# exist yet, reporting two failures for a run that was otherwise clean.
start_server() {
  [ "$HTTPD" != 0 ] && kill "$HTTPD" 2>/dev/null
  python3 /root/server.py >/dev/null 2>&1 &
  HTTPD=$!
  local i
  for i in $(seq 1 60); do
    ss -tlnH 2>/dev/null | grep -q ':8080' && return 0
    sleep 0.1
  done
  say "WARNING server did not start listening within 6 s"
  return 1
}
start_server

# probe <addr> [timeout_s] -> prints OPEN | REFUSED | TIMEOUT
# The distinction is the point: REFUSED means the kernel told us (reject),
# TIMEOUT means the packet vanished (drop), and an app experiences those
# completely differently.
probe() {
  python3 - "$1" "${2:-0.25}" <<'PY'
import socket, sys, errno
addr, to = sys.argv[1], float(sys.argv[2])
s = socket.socket(); s.settimeout(to)
try:
    s.connect((addr, 8080)); s.close(); print("OPEN")
except socket.timeout:
    print("TIMEOUT")
except OSError as e:
    print("REFUSED" if e.errno in (errno.ECONNREFUSED, errno.EHOSTUNREACH,
                                  errno.ENETUNREACH, errno.EACCES, errno.EPERM) else "TIMEOUT")
PY
}

server_alive() { [ "$(probe "$CONTROL" 0.25)" = OPEN ]; }

# ms since $1 (nanoseconds)
ms_since() { echo $(( ( $(date +%s%N) - $1 ) / 1000000 )); }

# How long until the probe stops being OPEN, and in what manner. Poll at 2 ms
# with a short per-probe timeout so a drop does not dominate the measurement.
time_to_blocked() {
  local addr="$1" limit_ms="${2:-2000}" t0 r
  t0=$(date +%s%N)
  while :; do
    r=$(probe "$addr" 0.08)
    [ "$r" != OPEN ] && { echo "$(ms_since "$t0") $r"; return 0; }
    [ "$(ms_since "$t0")" -gt "$limit_ms" ] && { echo "-1 STILL_OPEN"; return 1; }
    sleep 0.002
  done
}
time_to_open() {
  local addr="$1" limit_ms="${2:-2000}" t0
  t0=$(date +%s%N)
  while :; do
    [ "$(probe "$addr" 0.25)" = OPEN ] && { ms_since "$t0"; return 0; }
    [ "$(ms_since "$t0")" -gt "$limit_ms" ] && { echo "-1"; return 1; }
    sleep 0.002
  done
}

baseline_ok() {  # retry: a cold image can need a moment even after it listens
  local addr="$1" i r
  for i in 1 2 3 4 5 6 7 8 9 10; do
    r=$(probe "$addr" 0.5); [ "$r" = OPEN ] && { echo "$i"; return 0; }
    sleep 0.3
  done
  echo "$r"; return 1
}
if a=$(baseline_ok "$TARGET"); then say "baseline: target OPEN (attempt $a)"; else mark no "baseline" "target not reachable before any rule ($a)"; fi
if a=$(baseline_ok "$CONTROL"); then say "baseline: control OPEN (attempt $a)"; else mark no "baseline" "control not reachable ($a)"; fi

nft add table inet symbiot_s4 2>/dev/null
nft 'add chain inet symbiot_s4 output { type filter hook output priority 0; policy accept; }' 2>/dev/null

# ------------------------------- 1. block by IP: reject vs drop, apply and undo
# Both verdicts are measured, because the spec says "block" without saying which
# and the user-visible behaviour differs.
declare -A NFTMS APPMS MANNER
for verdict in reject drop; do
  A=(); U=(); N=(); M=""
  for i in 1 2 3; do
    if ! server_alive; then say "server died before $verdict cycle $i — restarting"; start_server; fi
    t0=$(date +%s%N)
    nft add rule inet symbiot_s4 output ip daddr "$TARGET" "$verdict"
    nftms=$(ms_since "$t0")
    read -r obs manner <<< "$(time_to_blocked "$TARGET" 2000)"
    nft flush chain inet symbiot_s4 output
    undo=$(time_to_open "$TARGET" 2000)
    A+=("$obs"); U+=("$undo"); N+=("$nftms"); M="$manner"
    say "$verdict cycle $i: nft returned in ${nftms} ms, first non-OPEN after ${obs} ms as ${manner}, undo ${undo} ms"
  done
  NFTMS[$verdict]=$(printf '%s\n' "${N[@]}" | sort -n | tail -1)
  APPMS[$verdict]=$(printf '%s\n' "${A[@]}" | sort -n | tail -1)
  MANNER[$verdict]="$M"
  wa=${APPMS[$verdict]}; wu=$(printf '%s\n' "${U[@]}" | sort -n | tail -1)
  if [ "$wa" -ge 0 ] && [ "$wa" -lt 1000 ] && [ "$wu" -ge 0 ] && [ "$wu" -lt 1000 ]; then
    mark ok "IP $verdict applies and undoes in < 1 s" "worst apply ${wa} ms (nft itself ${NFTMS[$verdict]} ms), worst undo ${wu} ms, seen as ${M}"
  else
    mark no "IP $verdict applies and undoes in < 1 s" "worst apply ${wa} ms, worst undo ${wu} ms"
  fi
  [ "$verdict" = reject ] && UNDO_REJECT=$wu || UNDO_DROP=$wu
done

# Specificity, with the server verified alive first — the earlier run reported a
# broad rule when in fact the HTTP server had died.
if ! server_alive; then say "server dead before the specificity check — restarting"; start_server; fi
say "specificity pre-check: server pid $HTTPD alive=$(kill -0 "$HTTPD" 2>/dev/null && echo yes || echo no), target=$(probe "$TARGET" 0.3) control=$(probe "$CONTROL" 0.3)"
nft add rule inet symbiot_s4 output ip daddr "$TARGET" reject
read -r _ _ <<< "$(time_to_blocked "$TARGET" 2000)"
CTRL=$(probe "$CONTROL" 0.5)
TGT=$(probe "$TARGET" 0.5)
say "specificity: target=$TGT control=$CTRL"
# If the control went down too, say why rather than guessing: is the server still
# running, is it still listening, and what does the kernel actually have loaded?
if [ "$CTRL" != OPEN ]; then
  say "DIAG server pid $HTTPD alive=$(kill -0 "$HTTPD" 2>/dev/null && echo yes || echo no)"
  say "DIAG listeners: $(ss -tlnH 2>/dev/null | tr -s ' ' | cut -d' ' -f4 | tr '\n' ' ')"
  say "DIAG addrs: $(ip -4 -o addr show 2>/dev/null | tr -s ' ' | cut -d' ' -f2,4 | tr '\n' ' ')"
  say "DIAG route to control: $(ip route get "$CONTROL" 2>/dev/null | head -1)"
  say "DIAG ruleset: $(nft list ruleset 2>/dev/null | tr -s ' \n' ' ' | cut -c1-240)"
  say "DIAG retry control: $(probe "$CONTROL" 1.0) then $(probe "$CONTROL" 1.0)"
fi
if [ "$CTRL" = OPEN ] && [ "$TGT" != OPEN ]; then
  mark ok "a block is specific" "$TARGET is $TGT while $CONTROL stays OPEN"
else
  mark no "a block is specific" "target=$TGT control=$CTRL — a rule for one address affected the other"
fi
nft flush chain inet symbiot_s4 output
time_to_open "$TARGET" 2000 >/dev/null

# --------------------------------------- 2. block by domain, which means a set
# nftables cannot match a DNS name. "Block by domain" can only be: resolve, put
# the addresses in a set, keep the set fresh. This measures the set path and the
# cost of refilling it, which is what a rotating CDN name actually costs.
echo "10.99.0.1 blocked.example" >> /etc/hosts
nft 'add set inet symbiot_s4 blocked_v4 { type ipv4_addr; flags interval; }' 2>/dev/null
nft add rule inet symbiot_s4 output ip daddr @blocked_v4 reject
RESOLVED=$(getent hosts blocked.example | awk '{print $1}' | head -1)
say "blocked.example resolves to ${RESOLVED:-nothing}"
SET_APPLY=-1; SET_NFT=-1; SET_MANNER=none; SET_UNDO=-1
if [ -n "$RESOLVED" ]; then
  if ! server_alive; then start_server; fi
  t0=$(date +%s%N)
  nft add element inet symbiot_s4 blocked_v4 "{ $RESOLVED }"
  SET_NFT=$(ms_since "$t0")
  read -r SET_APPLY SET_MANNER <<< "$(time_to_blocked "$RESOLVED" 2000)"
  nft delete element inet symbiot_s4 blocked_v4 "{ $RESOLVED }"
  SET_UNDO=$(time_to_open "$RESOLVED" 2000)
  say "set: nft ${SET_NFT} ms, observed ${SET_APPLY} ms as ${SET_MANNER}, undo ${SET_UNDO} ms"
  if [ "$SET_APPLY" -ge 0 ] && [ "$SET_APPLY" -lt 1000 ] && [ "$SET_UNDO" -ge 0 ] && [ "$SET_UNDO" -lt 1000 ]; then
    mark ok "domain block (resolve → set) applies and undoes in < 1 s" "apply ${SET_APPLY} ms, undo ${SET_UNDO} ms, seen as ${SET_MANNER}"
  else
    mark no "domain block (resolve → set) applies and undoes in < 1 s" "apply ${SET_APPLY} ms, undo ${SET_UNDO} ms"
  fi
fi
nft flush chain inet symbiot_s4 output

# How fast can a large set be filled? A CDN name is tens of rotating addresses.
nft 'add set inet symbiot_s4 bulk { type ipv4_addr; }' 2>/dev/null
BULK_N=10000
python3 - "$BULK_N" > /tmp/bulk.nft <<'PY'
import sys
n = int(sys.argv[1])
addrs = ", ".join(f"10.{(i>>16)&255}.{(i>>8)&255}.{i&255}" for i in range(1, n + 1))
print(f"add element inet symbiot_s4 bulk {{ {addrs} }}")
PY
T0=$(date +%s%N)
nft -f /tmp/bulk.nft && BULK_OK=1 || BULK_OK=0
BULK_MS=$(ms_since "$T0")
BULK_COUNT=$(nft -j list set inet symbiot_s4 bulk 2>/dev/null | python3 -c 'import json,sys
try:
    d = json.load(sys.stdin)
    for o in d.get("nftables", []):
        if "set" in o:
            print(len(o["set"].get("elem", []))); break
    else:
        print(0)
except Exception:
    print(-1)' 2>/dev/null || echo -1)
say "bulk set: ${BULK_N} elements in ${BULK_MS} ms (ok=$BULK_OK, set holds ${BULK_COUNT})"

# ------------------------------------- 3. per-program block, cgroup v2 matching
# The question users actually ask, and what Little Snitch does.
CG=/sys/fs/cgroup/s4app
CGROUP_SUPPORTED=0; CGROUP_WORKS=0; CG_INHERIT=unknown; CG_MANNER=none
if mkdir -p "$CG" 2>/dev/null; then
  CGROUP_SUPPORTED=1
  say "cgroup created: $CG (v2 unified: $( [ -f /sys/fs/cgroup/cgroup.controllers ] && echo yes || echo no ))"
  if ! server_alive; then start_server; fi

  : > /tmp/s4-in.txt; : > /tmp/s4-out.txt
  ( echo $BASHPID > "$CG/cgroup.procs" 2>/dev/null
    while :; do echo "IN-$(probe "$TARGET" 0.2)" >> /tmp/s4-in.txt; sleep 0.1; done ) &
  INPID=$!
  ( while :; do echo "OUT-$(probe "$TARGET" 0.2)" >> /tmp/s4-out.txt; sleep 0.1; done ) &
  OUTPID=$!
  sleep 1.2
  : > /tmp/s4-in.txt; : > /tmp/s4-out.txt
  sleep 1

  if nft add rule inet symbiot_s4 output socket cgroupv2 level 1 '"s4app"' reject 2>/tmp/s4-cgerr.txt; then
    sleep 1.5
    IN_BLOCKED=$(grep -c -v 'IN-OPEN' /tmp/s4-in.txt 2>/dev/null || true); IN_BLOCKED=${IN_BLOCKED:-0}
    IN_OPEN=$(grep -c 'IN-OPEN' /tmp/s4-in.txt 2>/dev/null || true);       IN_OPEN=${IN_OPEN:-0}
    OUT_OPEN=$(grep -c 'OUT-OPEN' /tmp/s4-out.txt 2>/dev/null || true);    OUT_OPEN=${OUT_OPEN:-0}
    OUT_BLOCKED=$(grep -c -v 'OUT-OPEN' /tmp/s4-out.txt 2>/dev/null || true); OUT_BLOCKED=${OUT_BLOCKED:-0}
    CG_MANNER=$(grep -v 'IN-OPEN' /tmp/s4-in.txt 2>/dev/null | head -1 | sed 's/^IN-//')
    say "cgroup rule: in-cgroup blocked=$IN_BLOCKED open=$IN_OPEN; outside open=$OUT_OPEN blocked=$OUT_BLOCKED; manner=${CG_MANNER:-none}"
    if [ "$IN_BLOCKED" -gt 0 ] && [ "$OUT_BLOCKED" -eq 0 ]; then
      CGROUP_WORKS=1
      mark ok "per-program block via cgroup v2" "in-cgroup blocked ${IN_BLOCKED}× as ${CG_MANNER:-?}; the program outside stayed open ${OUT_OPEN}×"
    elif [ "$IN_BLOCKED" -gt 0 ]; then
      mark no "per-program block via cgroup v2" "blocked in-cgroup but also blocked outside ${OUT_BLOCKED}× — not selective"
    else
      mark no "per-program block via cgroup v2" "rule accepted but the in-cgroup program was never blocked"
    fi
  else
    mark no "per-program block via cgroup v2" "nft rejected the rule: $(tr -d '\n' < /tmp/s4-cgerr.txt | cut -c1-160)"
  fi
  kill $INPID $OUTPID 2>/dev/null
  nft flush chain inet symbiot_s4 output 2>/dev/null
else
  mark no "per-program block via cgroup v2" "could not create a cgroup at $CG"
fi

# A per-app block a program escapes by forking or exec'ing is not a per-app block.
if [ "$CGROUP_WORKS" = 1 ]; then
  if ! server_alive; then start_server; fi
  nft add rule inet symbiot_s4 output socket cgroupv2 level 1 '"s4app"' reject
  R=$( ( echo $BASHPID > "$CG/cgroup.procs" 2>/dev/null
         echo "fork:$(probe "$TARGET" 0.3)"
         bash -c "echo exec:\$(python3 - $TARGET 0.3 <<'PY'
import socket, sys, errno
s = socket.socket(); s.settimeout(float(sys.argv[2]))
try:
    s.connect((sys.argv[1], 8080)); print('OPEN')
except socket.timeout: print('TIMEOUT')
except OSError as e: print('REFUSED' if e.errno == errno.ECONNREFUSED else 'TIMEOUT')
PY
)" ) 2>/dev/null )
  say "inheritance: $(echo "$R" | tr '\n' ' ')"
  if ! echo "$R" | grep -q ':OPEN'; then
    CG_INHERIT=inherited
    mark ok "cgroup block is inherited" "neither a forked nor an exec'd child got out: $(echo "$R" | tr '\n' ' ')"
  else
    CG_INHERIT=escaped
    mark no "cgroup block is inherited" "a child escaped: $(echo "$R" | tr '\n' ' ')"
  fi
  nft flush chain inet symbiot_s4 output
fi

# ------------------------------------------------------------------- teardown
kill "$HTTPD" 2>/dev/null
nft delete table inet symbiot_s4 2>/dev/null
LEFTOVER=$(nft list tables 2>/dev/null | grep -c symbiot_s4 || true); LEFTOVER=${LEFTOVER:-0}
[ "$LEFTOVER" = 0 ] \
  && mark ok "rules leave nothing behind" "the symbiot_s4 table is gone after teardown" \
  || mark no "rules leave nothing behind" "table still present"

cat <<EOF
S4_SUMMARY {"kernel":"$(uname -r)","nft":"$(nft --version 2>/dev/null | awk '{print $2}')","reject_nft_ms":${NFTMS[reject]:--1},"reject_observed_ms":${APPMS[reject]:--1},"reject_manner":"${MANNER[reject]:-none}","reject_undo_ms":${UNDO_REJECT:--1},"drop_nft_ms":${NFTMS[drop]:--1},"drop_observed_ms":${APPMS[drop]:--1},"drop_manner":"${MANNER[drop]:-none}","drop_undo_ms":${UNDO_DROP:--1},"set_nft_ms":$SET_NFT,"set_observed_ms":$SET_APPLY,"set_manner":"$SET_MANNER","set_undo_ms":$SET_UNDO,"bulk_elements":$BULK_N,"bulk_insert_ms":$BULK_MS,"bulk_held":$BULK_COUNT,"cgroup_supported":$CGROUP_SUPPORTED,"cgroup_selective":$CGROUP_WORKS,"cgroup_manner":"${CG_MANNER:-none}","cgroup_inherit":"$CG_INHERIT","checks_pass":$PASS,"checks_fail":$FAIL}
EOF
echo "S4_DONE"
