#!/bin/bash
# S11 — can route probing run without root abuse or long waits?
#
# Runs as root INSIDE a throwaway guest. Builds a real multi-hop network out of
# network namespaces and probes 20 destinations through it.
#
# Spike row: 10-discovery/FEASIBILITY-SPIKES.md §2, S11
#   Method:    traceroute-style probes from the Agent to 20 destinations
#   Pass mark: p95 < 10 s per destination, rate-limited, clean audit entries
#   Decision:  D-045 (Accepted; the privacy review is still outstanding)
#
# Why namespaces and not the internet: §1 forbids third-party hosts, and the
# question is about capabilities, latency and ICMP handling — all kernel
# behaviour. A netns chain gives genuine TTL expiry from genuine routers.
#
# Topology: a linear chain of 5 routers, with 4 destination addresses hanging off
# each one, so the 20 targets sit at hop depths 1 to 5.
#
#   root ns --- r1 --- r2 --- r3 --- r4 --- r5
#                |      |      |      |      |
#              4 dsts  4      4      4      4
#
# r3 is configured to NOT send ICMP time-exceeded, so every route through it has
# a silent hop — which is what `hop-path-routes` behaviour 4 stores as "*".
set -u

PASS=0; FAIL=0; NOTED=0
say() { echo "S11_LOG $*"; }
mark() {
  case "$1" in ok) PASS=$((PASS+1));; no) FAIL=$((FAIL+1));; *) NOTED=$((NOTED+1));; esac
  echo "S11_CHECK $(printf '%-4s' "$1") $2 — $3"
}
AUDIT=/tmp/s11-audit.jsonl
PROBE=/usr/local/bin/probe.py
say "kernel $(uname -r)"
[ -x "$PROBE" ] || { mark no "prober present" "nothing at $PROBE"; echo "S11_DONE"; exit 1; }

# ------------------------------------------------------------------ topology
build() {
  local prev_ns="" i
  sysctl -qw net.ipv4.ip_forward=1
  for i in 1 2 3 4 5; do
    ip netns add "r$i"
    ip netns exec "r$i" sysctl -qw net.ipv4.ip_forward=1
    ip netns exec "r$i" ip link set lo up
    if [ -z "$prev_ns" ]; then
      # root ns <-> r1 on 10.11.0.0/30
      ip link add "v0a" type veth peer name "v0b"
      ip link set "v0b" netns r1
      ip addr add 10.11.0.1/30 dev v0a; ip link set v0a up
      ip netns exec r1 ip addr add 10.11.0.2/30 dev v0b
      ip netns exec r1 ip link set v0b up
    else
      # r(i-1) <-> r(i) on 10.11.<i>.0/30
      ip netns exec "$prev_ns" ip link add "p${i}a" type veth peer name "p${i}b"
      ip netns exec "$prev_ns" ip link set "p${i}b" netns "r$i"
      ip netns exec "$prev_ns" ip addr add "10.11.$i.1/30" dev "p${i}a"
      ip netns exec "$prev_ns" ip link set "p${i}a" up
      ip netns exec "r$i" ip addr add "10.11.$i.2/30" dev "p${i}b"
      ip netns exec "r$i" ip link set "p${i}b" up
    fi
    # Four destination addresses on this router's loopback.
    local j
    for j in 1 2 3 4; do
      ip netns exec "r$i" ip addr add "10.9$i.0.$j/32" dev lo
    done
    prev_ns="r$i"
  done

  # Forward routing: root ns reaches every 10.9x.0.0/24 via r1.
  for i in 1 2 3 4 5; do ip route add "10.9$i.0.0/24" via 10.11.0.2; done
  # Each router forwards deeper subnets onward, and knows the way back.
  for i in 1 2 3 4 5; do
    local nxt=$((i+1))
    if [ "$nxt" -le 5 ]; then
      local k
      for k in $(seq "$nxt" 5); do
        ip netns exec "r$i" ip route add "10.9$k.0.0/24" via "10.11.$nxt.2"
      done
    fi
    if [ "$i" -eq 1 ]; then
      ip netns exec r1 ip route add 10.11.0.0/30 dev v0b
    else
      ip netns exec "r$i" ip route add default via "10.11.$i.1"
    fi
  done

  # behaviour 4: a silent hop. r3 drops its own outbound ICMP time-exceeded.
  ip netns exec r3 sysctl -qw net.ipv4.icmp_ratelimit=0 2>/dev/null || true
  if ip netns exec r3 nft add table ip s11 2>/dev/null; then
    ip netns exec r3 nft 'add chain ip s11 out { type filter hook output priority 0; }'
    ip netns exec r3 nft 'add rule ip s11 out icmp type time-exceeded drop'
    say "r3 configured to drop ICMP time-exceeded (silent hop)"
  else
    say "no nft in guest: r3 will answer, so no silent hop is produced"
  fi
  # Generous ICMP rate limits everywhere else, so what we measure is the route
  # and not Linux's default 1-per-second ICMP throttle.
  for i in 1 2 4 5; do ip netns exec "r$i" sysctl -qw net.ipv4.icmp_ratelimit=0 >/dev/null; done
  sysctl -qw net.ipv4.icmp_ratelimit=0 >/dev/null
}

TARGETS=""
for i in 1 2 3 4 5; do for j in 1 2 3 4; do TARGETS="$TARGETS,10.9$i.0.$j"; done; done
TARGETS="${TARGETS#,}"

say "building topology"
build 2>/tmp/s11-build.err || true
if [ -s /tmp/s11-build.err ]; then say "build warnings: $(tr -d '\n' < /tmp/s11-build.err | cut -c1-200)"; fi
say "20 targets at depths 1-5: $(echo "$TARGETS" | cut -c1-90)..."

# Sanity: can the root ns reach the far end at all?
if ping -c1 -W2 10.95.0.1 >/dev/null 2>&1; then
  mark ok "the 5-hop topology forwards" "10.95.0.1 (depth 5) answers from the root namespace"
else
  mark no "the 5-hop topology forwards" "the far end is unreachable; nothing below is meaningful"
fi

# --------------------------- 1. the capability question (the S1 gap)
# An unprivileged user with no capabilities at all. If UDP+IP_RECVERR works
# here, `hop-path-routes` needs no CAP_NET_RAW and the gap S1 flagged is closed.
id -u s11user >/dev/null 2>&1 || useradd -m -s /bin/sh s11user
chmod 755 "$PROBE"
: > "$AUDIT"; chmod 666 "$AUDIT"

run_as_user() { # run_as_user <mode> [extra args...]
  local mode="$1"; shift
  setpriv --reuid=$(id -u s11user) --regid=$(id -g s11user) --clear-groups \
    --inh-caps=-all --bounding-set=-all \
    python3 "$PROBE" --mode "$mode" --targets "$TARGETS" --timeout-ms 300 \
    --audit "$AUDIT" "$@" 2>&1 | grep -E 'S11_PROBE|S11_ROUTE|Error|error' | head -25
}

say "--- unprivileged (uid $(id -u s11user), ALL capabilities dropped from the bounding set) ---"
for mode in udp-recverr icmp-dgram raw; do
  OUT=$(run_as_user "$mode")
  echo "$OUT" | grep -q S11_PROBE && echo "$OUT" | grep -oE 'S11_PROBE \{.*\}' | sed 's/^/S11_RESULT unpriv /' || say "  $mode produced no result: $(echo "$OUT" | tr -d '\n' | cut -c1-140)"
done

# What the kernel allows a ping socket depends on this; record it either way.
say "net.ipv4.ping_group_range = $(sysctl -n net.ipv4.ping_group_range)"

say "--- as root, for comparison ---"
for mode in udp-recverr icmp-dgram raw; do
  OUT=$(python3 "$PROBE" --mode "$mode" --targets "$TARGETS" --timeout-ms 300 --audit "$AUDIT" 2>&1 | grep -E 'S11_PROBE|Error|error' | head -5)
  echo "$OUT" | grep -oE 'S11_PROBE \{.*\}' | sed 's/^/S11_RESULT root /' || say "  root $mode: $(echo "$OUT" | tr -d '\n' | cut -c1-140)"
done

# Judge the capability question from the unprivileged UDP run.
UNPRIV_UDP=$(run_as_user udp-recverr --json | grep -oE 'S11_PROBE \{.*\}' | head -1)
if [ -n "$UNPRIV_UDP" ]; then
  OKN=$(echo "$UNPRIV_UDP" | python3 -c 'import json,sys; print(json.loads(sys.stdin.read().split("S11_PROBE ",1)[1])["ok"])')
  P95=$(echo "$UNPRIV_UDP" | python3 -c 'import json,sys; d=json.loads(sys.stdin.read().split("S11_PROBE ",1)[1]); print(d["p95_s"] if d["p95_s"] is not None else -1)')
  if [ "$OKN" -ge 20 ]; then
    mark ok "route probing needs NO capability" "20 of 20 destinations traced with UDP+IP_RECVERR, all capabilities dropped. The CAP_NET_RAW gap S1 flagged does not apply to the specced UDP method"
  elif [ "$OKN" -gt 0 ]; then
    mark note "route probing mostly works unprivileged" "$OKN of 20 traced with no capabilities"
  else
    mark no "route probing needs NO capability" "0 of 20 traced unprivileged"
  fi
  # pass mark: p95 < 10 s per destination
  if [ "$(python3 -c "print(1 if $P95 >= 0 and $P95 < 10 else 0)")" = 1 ]; then
    mark ok "p95 under 10 s per destination" "p95 = ${P95} s unprivileged over 20 destinations"
  else
    mark no "p95 under 10 s per destination" "p95 = ${P95} s"
  fi
else
  mark no "route probing needs NO capability" "the unprivileged UDP run produced nothing"
fi

# --------------------------- 2. silent hops (behaviour 4)
SIL=$(python3 "$PROBE" --mode udp-recverr --targets 10.95.0.1 --timeout-ms 300 --json 2>/dev/null | grep -oE 'S11_ROUTE \{.*\}' | head -1)
say "route to the deepest target: $(echo "$SIL" | cut -c1-200)"
if echo "$SIL" | grep -q '"\*"'; then
  mark ok "a silent hop is recorded as *" "r3 drops ICMP time-exceeded and the hop list keeps its place"
else
  mark note "a silent hop is recorded as *" "no '*' in the route — either nft is absent in this image or r3 answered anyway"
fi

# --------------------------- 3. the rate limit (behaviour 3)
# 20 probes at 60/min should take at least 19 intervals = 19 s.
say "--- rate limit: 20 destinations at routes.max_probes_per_min = 60 ---"
RL=$(python3 "$PROBE" --mode udp-recverr --targets "$TARGETS" --timeout-ms 300 --per-min 60 2>/dev/null | grep -oE 'S11_PROBE \{.*\}')
echo "$RL" | sed 's/^/S11_RESULT ratelimited /'
TOT=$(echo "$RL" | python3 -c 'import json,sys; print(json.loads(sys.stdin.read().split("S11_PROBE ",1)[1])["total_s"])' 2>/dev/null || echo 0)
if [ "$(python3 -c "print(1 if $TOT >= 19 else 0)")" = 1 ]; then
  mark ok "the machine-wide rate limit holds" "20 probes at 60/min took ${TOT} s (>= 19 s of enforced spacing)"
else
  mark no "the machine-wide rate limit holds" "20 probes at 60/min took only ${TOT} s"
fi

# --------------------------- 4. audit entries (pass mark: "clean audit entries")
LINES=$(wc -l < "$AUDIT")
BAD=$(python3 - "$AUDIT" <<'PY'
import json, sys
bad = 0
need = {"ts", "action", "target", "mode", "hops", "elapsed_s", "labels"}
for line in open(sys.argv[1]):
    line = line.strip()
    if not line:
        continue
    try:
        d = json.loads(line)
    except Exception:
        bad += 1
        continue
    if not need <= set(d) or d["action"] != "routes.probe" or "symbiot_self" not in d["labels"]:
        bad += 1
print(bad)
PY
)
say "audit: $LINES entries, $BAD malformed"
if [ "$LINES" -gt 0 ] && [ "$BAD" -eq 0 ]; then
  mark ok "every probe leaves a clean audit entry" "$LINES entries, all valid JSON with action=routes.probe and the symbiot_self label"
else
  mark no "every probe leaves a clean audit entry" "$LINES entries, $BAD malformed"
fi

# --------------------------- 5. the default-off promise (behaviour 1)
mark note "behaviour 1 (default off) is not testable here" "there is no config plumbing in this spike; it is a one-line check in the real daemon, but it is the behaviour the whole privacy argument for D-045 rests on"

echo "S11_SUMMARY {\"kernel\":\"$(uname -r)\",\"targets\":20,\"audit_lines\":$LINES,\"audit_bad\":$BAD,\"checks_pass\":$PASS,\"checks_fail\":$FAIL,\"checks_noted\":$NOTED}"
echo "S11_DONE"
