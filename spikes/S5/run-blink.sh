#!/usr/bin/env bash
# S5 — run the render probe in Blink (Chrome) and collect one S5_SUMMARY per run.
#
# This is the BRACKET, not the answer: Tauri on Linux is WebKitGTK, not Blink.
# It exists because WebKitGTK cannot be built against on this machine yet (the
# -dev packages are missing) while the runtime is present, and because Blink
# gives an upper bound that the real number has to sit under.
#
# A throwaway profile is used so the user's own Chrome profile is never touched.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${OUT:-$HERE/logs/matrix-blink.jsonl}"
SECS="${SECS:-20}"
PROFILE=/tmp/s5-chrome-profile
mkdir -p "$HERE/logs"

run() {
  local label="$1"; shift
  local qs="$1"; shift
  rm -rf "$PROFILE"
  local url="file://$HERE/app/dist/index.html?${qs}&seconds=${SECS}"
  local log=/tmp/s5-chrome-$label.log
  timeout $((SECS + 40)) google-chrome \
    --user-data-dir="$PROFILE" --no-first-run --no-default-browser-check \
    --disable-features=Translate --window-size=1440,900 \
    --enable-logging=stderr --v=1 "$url" >"$log" 2>&1
  local line
  line=$(grep -o 'S5_SUMMARY {.*}' "$log" | tail -1)
  if [ -z "$line" ]; then
    echo "FAILED  $label (no summary; see $log)"
    return 1
  fi
  # Tag the row with its label so the matrix is readable.
  python3 - "$label" "$line" >>"$OUT" <<'PY'
import json, sys
lab, line = sys.argv[1], sys.argv[2]
d = json.loads(line.split("S5_SUMMARY ", 1)[1])
d["label"] = lab
print("S5_SUMMARY " + json.dumps(d))
PY
  echo "$line" | python3 -c "
import sys, json
d = json.loads(sys.stdin.read().split('S5_SUMMARY ',1)[1])
print(f\"{'$label':<28} fps={d['fps_from_median']:>5.1f} globe={d['globe_ms_p50']:>6.2f}/{d['globe_ms_p99']:>6.2f} \"
      f\"list={d['list_ms_p50']:>5.2f}/{d['list_ms_p99']:>5.2f} budget={d['frame_budget_used_pct_p50']:>5.1f}%/{d['frame_budget_used_pct_p99']:>6.1f}% \"
      f\"arcs={d['arcs_peak']:>5}{'B' if d['bundled_at_end'] else ' '} ev/s={d['events_per_s_in']:>5} heap={d['js_heap_mb']}MB\")"
}

: >"$OUT"
echo "--- the two readings of event-stream-view behavior 1, at 500 endpoints ---"
run "throttled-3s-500ep"   "mode=synthetic&rate=1000&endpoints=500&throttle=3"
run "unthrottled-500ep"    "mode=synthetic&rate=1000&endpoints=500&throttle=0"
echo "--- endpoint count: the section budget names 500 ---"
run "unthrottled-150ep"    "mode=synthetic&rate=1000&endpoints=150&throttle=0"
run "unthrottled-1000ep"   "mode=synthetic&rate=1000&endpoints=1000&throttle=0"
echo "--- what globe behavior 7's arc bundling is worth ---"
run "nobundle-500ep"       "mode=synthetic&rate=1000&endpoints=500&throttle=0&bundle=0"
echo "--- idle (the 60 fps idle half of the spike row) and reduced motion ---"
run "idle-500ep"           "mode=synthetic&rate=0&endpoints=500&throttle=0"
run "reduced-500ep"        "mode=synthetic&rate=1000&endpoints=500&throttle=0&reduced=1"
echo
echo "wrote $OUT"
