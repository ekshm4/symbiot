#!/usr/bin/env bash
# S5 — the matrix that matters: WebKitGTK, the engine Tauri renders in.
#
# The webkit2gtk-4.1 runtime and typelib are installed here even though the
# -dev package is not, so gjs can host a real WebView without installing
# anything. See webkit-probe.js for what this is and is not.
#
# Memory is sampled over the probe's OWN process tree (UI + WebKitWebProcess +
# WebKitNetworkProcess), not by command name: the first version of this summed
# `ps -eo rss,comm` and silently included three unrelated GNOME gjs processes
# and some stale mock agents, reporting ~900 MB for a canvas page. Both RSS and
# PSS are recorded, because RSS double-counts the memory WebKit's processes
# share and the `< 300 MB` mark does not say which it means.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${OUT:-$HERE/logs/matrix-webkit.jsonl}"
SECS="${SECS:-20}"
AGENT="$HERE/mock-agent/target/release/s5-mock-agent"
mkdir -p "$HERE/logs"

run() {
  local label="$1" qs="$2" sock="$3" emit="$4" rate="$5" endpoints="$6"
  local log=/tmp/s5-wk-$label.log memf="$HERE/logs/mem-$label.tsv"
  local agentpid="" mempid="" probepid=""

  if [ -n "$sock" ]; then
    rm -f "$sock"
    "$AGENT" --socket "$sock" --rate "$rate" --endpoints "$endpoints" --dur $((SECS + 8)) \
      >/tmp/s5-agent-"$label".err 2>&1 &
    agentpid=$!
    sleep 1
  fi

  timeout $((SECS + 40)) gjs "$HERE/webkit-probe.js" \
    "file://$HERE/app/dist/index.html?${qs}&seconds=${SECS}" "$SECS" "$sock" "$emit" \
    >"$log" 2>&1 &
  probepid=$!

  python3 "$HERE/memsample.py" "$probepid" "$memf" 0.5 >/dev/null 2>&1 &
  mempid=$!

  wait "$probepid" 2>/dev/null
  kill "$mempid" 2>/dev/null
  [ -n "$agentpid" ] && kill "$agentpid" 2>/dev/null

  local peak_rss peak_pss line bridge
  peak_rss=$(awk 'NR>1 {if ($3>m) m=$3} END {print m+0}' "$memf" 2>/dev/null)
  peak_pss=$(awk 'NR>1 {if ($4>m) m=$4} END {print m+0}' "$memf" 2>/dev/null)
  line=$(grep -o 'S5_SUMMARY {.*}' "$log" | tail -1)
  bridge=$(grep -o 'S5_BRIDGE {.*}' "$log" | tail -1)

  if [ -z "$line" ]; then
    echo "FAILED  $label (no summary; see $log)"
    return 1
  fi

  LABEL="$label" PRSS="${peak_rss:-0}" PPSS="${peak_pss:-0}" LINE="$line" BRIDGE="${bridge:-}" \
    python3 - >>"$OUT" <<'PY'
import json, os
d = json.loads(os.environ["LINE"].split("S5_SUMMARY ", 1)[1])
d["label"] = os.environ["LABEL"]
d["peak_rss_mb_tree"] = round(int(os.environ["PRSS"] or 0) / 1024, 1)
d["peak_pss_mb_tree"] = round(int(os.environ["PPSS"] or 0) / 1024, 1)
b = os.environ.get("BRIDGE") or ""
if b:
    d["bridge"] = json.loads(b.split("S5_BRIDGE ", 1)[1])
print("S5_SUMMARY " + json.dumps(d))
PY

  tail -1 "$OUT" | python3 -c '
import sys, json
d = json.loads(sys.stdin.read().split("S5_SUMMARY ", 1)[1])
b = d.get("bridge") or {}
print("{:<24} fps={:>5.1f} globe={:>6.3f} list={:>6.3f} budget={:>5.1f}% arcs={:>5}{} ev/s={:>5} rss={:>6.1f} pss={:>6.1f}MB batches={:>6} 60fps={}".format(
    d["label"], d["fps_from_median"], d["globe_ms_mean"], d["list_ms_mean"],
    d["frame_budget_used_pct_mean"], d["arcs_peak"], "B" if d["bundled_at_end"] else " ",
    d["events_per_s_in"], d["peak_rss_mb_tree"], d["peak_pss_mb_tree"],
    str(b.get("batches", "-")), "yes" if d["meets_60fps"] else "NO"))'
}

: >"$OUT"
echo "=== over the real Unix socket (mode=native) ==="
run "sock-500ep-unthrot"  "mode=native&rate=1000&endpoints=500&throttle=0"  /tmp/s5-a.sock 16 1000 500
run "sock-500ep-throt3"   "mode=native&rate=1000&endpoints=500&throttle=3"  /tmp/s5-b.sock 16 1000 500
echo "=== the bridge's batching interval — the one design choice in the App's Rust side ==="
run "sock-emit1ms"        "mode=native&rate=1000&endpoints=500&throttle=0"  /tmp/s5-c.sock 1  1000 500
run "sock-emit50ms"       "mode=native&rate=1000&endpoints=500&throttle=0"  /tmp/s5-d.sock 50 1000 500
echo "=== endpoint count: the section budget names 500 ==="
run "sock-150ep"          "mode=native&rate=1000&endpoints=150&throttle=0"  /tmp/s5-e.sock 16 1000 150
run "sock-1000ep"         "mode=native&rate=1000&endpoints=1000&throttle=0" /tmp/s5-f.sock 16 1000 1000
run "sock-2000ep"         "mode=native&rate=1000&endpoints=2000&throttle=0" /tmp/s5-g.sock 16 1000 2000
echo "=== what globe behavior 7's arc bundling is worth ==="
run "sock-nobundle"       "mode=native&rate=1000&endpoints=500&throttle=0&bundle=0" /tmp/s5-h.sock 16 1000 500
echo "=== a desktop rate (S2 measured ~200/s) and idle ==="
run "sock-200eps"         "mode=native&rate=200&endpoints=500&throttle=0"   /tmp/s5-i.sock 16 200 500
run "synthetic-idle"      "mode=synthetic&rate=0&endpoints=500&throttle=0"  "" 16 0 500
echo "=== reduced motion (globe behavior 9) ==="
run "sock-reduced"        "mode=native&rate=1000&endpoints=500&throttle=0&reduced=1" /tmp/s5-j.sock 16 1000 500
echo
echo "wrote $OUT"
