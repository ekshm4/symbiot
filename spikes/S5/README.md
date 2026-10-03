# S5 — App render budget spike

Throwaway feasibility code. Answers one question: can the Tauri App render the
live stream and the Globe smoothly from the Unix socket? See `RESULT.md` for the
answer **once it has run** — as of this commit the code is written and **nothing
has been measured**.

- `mock-agent/` — the Agent side of `app-agent-protocol.md`: newline-delimited
  JSON-RPC 2.0 over a Unix socket, `system.hello` handshake, `geo.status`,
  `destinations.list`, `events.subscribe` streaming at a paced rate. No
  dependencies.
- `app/dist/index.html` — the whole webview in one static file: virtualized
  event list, canvas-2D globe with arc bundling, and the frame-timing harness.
  No npm, no bundler, no CDN (`globe` behavior 10: the view makes no network
  requests). Runs unchanged in a plain browser, which is how the Blink/WebKitGTK
  comparison gets made.
- `app/src-tauri/` — Tauri v2 (D-003) shell that owns the socket and batches
  events into the webview once per interval rather than one IPC message per
  event.

## What `logs/` holds

- `matrix-webkit.jsonl` / `matrix-blink.jsonl` — one `S5_SUMMARY` row per run,
  each WebKitGTK row carrying the host-side `bridge` counters. **This is the
  evidence `RESULT.md` cites**; every figure in it comes from here.
- `mem-*.tsv` — memory sampled every 0.5 s over the probe's own process tree
  (RSS and PSS), one file per run, written by `memsample.py`.
- `raw/` — the filtered stdout of each run: the `S5_PROBE` load and boot lines,
  the summary, the bridge counters, and any console errors or warnings.
  Chrome's full verbose logs (~370 KB each, almost entirely unrelated GPU and
  network chatter) are **deliberately not kept** — the numbers from them are
  already in the `.jsonl`.
- `environment.txt` — kernel, distro, CPU, GPU, engine and toolchain versions.

## Status

**Not yet built or run.** It needs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`,
`libxdo-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `cmake` and
`pkg-config`, none of which are installed on this machine.

The synthetic mode needs none of that and should be run first (below), because
it isolates render cost from transport and will answer most of the question in
any browser.

## What it measures, and against which numbers

The spike row in `10-discovery/FEASIBILITY-SPIKES.md` §2 says "60 fps idle,
≥ 30 fps under 1k events/s, App RSS < 300 MB". Two specs are more specific, and
those are what the harness scores against:

| Source | Number |
|---|---|
| `01-frontend/09-visual-views/SECTION.md` | Globe **60 fps with 500 endpoints** on integrated GPU; **30 fps floor** on a Pi-class display |
| `globe` behavior 7 | above **150 simultaneous arcs**, bundle and show a density ring |
| `event-stream-view` behavior 1 | the stream visually adds at most **one row per `ui.event_rate_sec`** (default 3) while the table shows everything |
| `event-stream-view` behavior 4 | pause freezes rendering, keeps buffering up to **10,000** |

That third line matters: it means "1,000 events/s" in the spike row is **not**
1,000 rendered rows per second. `?throttle=0` measures the unthrottled reading
and `?throttle=3` the spec's, so the write-up can say which budget was met under
which interpretation rather than picking one silently.

## Running it

Synthetic mode — no system dependencies, isolates render cost:

```sh
# any browser; add &throttle=0 for the unthrottled reading
xdg-open 'app/dist/index.html?mode=synthetic&rate=1000&endpoints=500&seconds=30'
```

Through the real socket, once the dependencies are installed:

```sh
cd mock-agent && cargo build --release
./target/release/s5-mock-agent --socket /tmp/s5-agent.sock --rate 1000 --endpoints 500 --dur 60 &

cd ../app/src-tauri && cargo run --release -- --socket /tmp/s5-agent.sock --emit-ms 16
# then in the window's URL: ?mode=tauri&rate=1000&endpoints=500&seconds=30
```

Each run prints one `S5_SUMMARY {...}` JSON line (and `S5_BRIDGE {...}` from the
Rust side), matching the `S6_SUMMARY` / `S2` convention. Collect them under
`logs/`.

Knobs worth sweeping: `--emit-ms` (1 vs 16 vs 50 — the IPC batching interval,
which is the spike's own main design choice), `?bundle=0` to disable arc
bundling and see what behavior 7 is worth, `?endpoints=` 150 / 500 / 1000, and
`?reduced=1` for behavior 9.

## Known gaps in the code as written

- The globe is **canvas 2D**, not WebGL. That is the pessimistic renderer: if it
  meets the budget, WebGL does too. The reverse does not follow, so a miss here
  is not yet a verdict on the design.
- Coastlines are a graticule stand-in, not bundled Natural Earth geometry, so
  the per-frame path cost is lower than the real view's.
- `destinations.list`, `geo.status`, `events.subscribe` only. No
  `events.query`, no reconnect/replay (contract §6), no filter chips, no
  details panel, no `SO_PEERCRED` check.
- RSS is not captured in-page (`performance.memory` is a JS-heap figure and is
  absent in WebKitGTK); the App's RSS against the < 300 MB mark has to be read
  from `/proc` while it runs.

Never merged into product code.
