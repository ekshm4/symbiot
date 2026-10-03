# S5 — Can the Tauri App render the live stream and the Globe smoothly from the Unix socket?

**Spike row:** `10-discovery/FEASIBILITY-SPIKES.md` §2, S5 · **Decision touched:** D-003
**Run:** 2026-10-03 · **Time box:** 3 days · **Used:** about two hours
**Pass mark:** 60 fps idle, ≥ 30 fps under 1k events/s, App RSS < 300 MB

## 1. Answer

**PARTIAL.** Rendering is a decisive pass and is not the risk anyone thought it
was. Memory misses its mark. And the measurement was taken in the right
rendering engine but **not in Tauri**, which is the one caveat that limits what
this proves.

- **Frames: pass, with about 6× headroom.** WebKitGTK holds **58.8 fps** (a
  60 Hz vsync) in *every* configuration tested — 1,000 events/s, 500 endpoints,
  ~4,070 simultaneous arcs, bundling disabled, 2,000 endpoints, 90 seconds
  continuous. The globe costs **0.43–1.59 ms** and the list **0.03–1.32 ms** of
  a 16.67 ms frame: **5.0% to 16.6% of the frame budget**.
- **Transport: pass.** Over a real Unix socket speaking
  `app-agent-protocol.md`, ~1,000 events/s arrived and were injected in ~1,700
  batches with **zero injection failures**, while frames held.
- **Memory: miss.** Peak **357 MB PSS / 571 MB RSS** at 1,000 events/s against
  a **< 300 MB** mark. It is met only at idle (215 MB PSS) and at the ~200
  events/s desktop rate S2 measured (256 MB PSS). By RSS it is missed
  everywhere, including idle.
- **The 30 fps floor is never approached.** The spike row's worry — "rendering
  1,000 events/s on an older laptop" — does not materialise.

**What this is not.** Tauri could not be built on this machine: the
`libwebkit2gtk-4.1-dev` headers are absent and installing them was not
available to me. But the **runtime and its GObject typelib are installed**, so
the probe hosts a real `WebKit2` 4.1 WebView from `gjs` and loads the same page
(`webkit-probe.js`). That is **the same renderer Tauri uses — WebKitGTK 2.52.6,
not Blink** — with the same architecture on the native side (host owns the
socket, batches, injects). What differs is the host process and the injection
call: `gjs` + GTK3 + `run_javascript` here, a small Rust binary + Tauri's event
emit there. So the **frame numbers should transfer closely and the memory number
should not** — gjs carries GNOME's JS engine and GI stack that Tauri does not.
§2.6 says what is left to confirm.

## 2. Numbers

`logs/environment.txt` applies as in S6: Ubuntu 24.04.4, kernel 7.0.0-31,
i5-1135G7 (4 cores / 8 threads), **Iris Xe integrated GPU — which is exactly the
"integrated GPU" the section budget names** — on Wayland at 1440×900.
WebKitGTK **2.52.6**. Raw rows in `logs/matrix-webkit.jsonl` (the engine that
matters) and `logs/matrix-blink.jsonl` (Chrome, as an upper bound).

### 2.0 Which numbers this is judged against

The spike row is vaguer than the specs, so the specs win:

| Source | Number |
|---|---|
| `01-frontend/09-visual-views/SECTION.md` | Globe **60 fps with 500 endpoints on integrated GPU**; **30 fps floor** on a Pi-class display |
| `globe` behavior 7 | above **150 simultaneous arcs**, bundle and show a density ring |
| `event-stream-view` behavior 1 | the stream adds at most **one row per `ui.event_rate_sec`** (default 3) while the table shows everything |
| `event-stream-view` behavior 4 | pause freezes rendering, keeps buffering, **up to 10,000** |
| S5 row | 60 fps idle · ≥ 30 fps at 1k ev/s · **App RSS < 300 MB** |

| Budget | Verdict |
|---|---|
| 60 fps idle | **met** — 58.8 fps, 5.0% of the frame budget used |
| 60 fps, 500 endpoints, integrated GPU | **met** — 58.8 fps, 9.7% used, at 1,000 ev/s |
| ≥ 30 fps at 1,000 events/s | **met with ~6× headroom** |
| App RSS < 300 MB | **missed** — 571 MB RSS / 357 MB PSS at 1,000 ev/s; met at 200 ev/s by PSS only |
| 30 fps floor on a Pi | **not measured** — no Pi, same gap as S1, S2, S3, S6 |

### 2.1 WebKitGTK over the real Unix socket

20 s runs, `emit-ms` 16, unthrottled list unless stated
(`logs/matrix-webkit.jsonl`). `globe` and `list` are mean ms **inside the draw
calls**, which is the number that discriminates (see §3.1).

| Run | fps | globe ms | list ms | frame budget | arcs peak | ev/s | RSS | PSS |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 500 endpoints, unthrottled | 58.8 | 0.703 | 0.920 | **9.7%** | 4,074 B | 996 | 571 MB | 357 MB |
| 500 endpoints, `ui.event_rate_sec=3` | 58.8 | 1.208 | 0.234 | 8.7% | 4,053 B | 999 | 533 MB | 319 MB |
| 150 endpoints | 58.8 | 0.760 | 1.159 | 11.5% | 4,057 B | 996 | 552 MB | 336 MB |
| 1,000 endpoints | 58.8 | 1.184 | 1.081 | 13.6% | 4,072 B | 996 | 579 MB | 363 MB |
| 2,000 endpoints | 58.8 | 1.585 | 1.176 | 16.6% | 4,070 B | 996 | 549 MB | 333 MB |
| bundling **off** | 58.8 | 1.346 | 1.298 | 15.9% | 4,078 | 999 | 547 MB | 331 MB |
| 200 ev/s (S2's desktop rate) | 58.8 | 0.426 | 1.150 | 9.5% | 806 B | 200 | 471 MB | **256 MB** |
| idle | 58.8 | 0.806 | 0.032 | **5.0%** | 0 | 0 | 425 MB | **215 MB** |
| reduced motion | 58.8 | 1.397 | 0.950 | 14.1% | 4,066 B | 999 | 554 MB | 340 MB |

`B` marks runs where behavior 7's bundling was active — which is **all of
them** except the one with it disabled. See §3.2.

Endpoint count barely registers up to 500 (0.70–0.76 ms, inside run-to-run
noise) and only starts costing at 1,000–2,000 (1.18–1.59 ms). The budget's 500
is comfortably inside the flat part of the curve.

### 2.2 Sustained, 90 seconds

`logs/mem-leak-90s.tsv`, 1,000 ev/s, 500 endpoints:

| t | 1 s | 15 s | 30 s | 45 s | 61 s | 76 s | 91 s |
|---|---:|---:|---:|---:|---:|---:|---:|
| RSS | 442 MB | 516 MB | 559 MB | 573 MB | 576 MB | 574 MB | 595 MB |
| PSS | 226 MB | 300 MB | 343 MB | 357 MB | 360 MB | 358 MB | 379 MB |

**58.8 fps held for the full 90 s**, 10.5% of the frame budget, 89,698 events
in, 79,698 shed by the 10,000-row cap (behavior 4 working). Memory **plateaus
around 357–360 MB PSS by 45 s** — it is bounded by the row cap and the arc
window, not leaking — with a residual drift of ~20 MB over the last 45 s that
is worth a longer run before it is called flat.

### 2.3 Memory, decomposed

From `logs/mem-sock-500ep-unthrot.tsv`, four processes: `gjs`,
`WebKitWebProcess`, `WebKitNetworkProcess`, `timeout`.

| State | RSS | PSS |
|---|---:|---:|
| page loaded, nothing streaming | 429 MB | **216 MB** |
| 1,000 ev/s, 500 endpoints, peak | 571 MB | 357 MB |

So **216 MB PSS is the floor just to have a WebKitGTK webview open**, and the
App's own data adds ~140 MB. Against a 300 MB budget that floor leaves ~85 MB
for everything Symbiot does. That is the finding, and it is a budgeting problem
rather than a rendering one.

### 2.4 The bridge's batching interval

The one real design choice on the App's native side — how often the Rust side
hands events to the webview:

| `emit-ms` | Batches in 20 s | globe ms | list ms | frame budget |
|---|---:|---:|---:|---:|
| 1 | **20,897** | 0.918 | 1.319 | 13.4% |
| 16 | 1,695 | 0.703 | 0.920 | 9.7% |
| 50 | 558 | 0.759 | 0.749 | **9.0%** |

**Batching per-event is the wrong end.** 1 ms costs the most, not the least:
each injection is a JS boundary crossing, and 20,897 of them cost more than the
larger batches they save. 16–50 ms is the right range; one emit per event (the
obvious implementation) would be ~1,000/s and worse still.

### 2.5 Blink, as an upper bound

Same page in Chrome (`logs/matrix-blink.jsonl`): 59.9 fps everywhere, globe
0.3–0.8 ms p50, frame budget 5.4–6.6% p50. Faster than WebKitGTK, as expected,
and it does not change any verdict — WebKitGTK already passes. Recorded because
a Blink-only measurement would have been the wrong answer to this row, and
because the two bracket each other.

### 2.6 What would still differ under real Tauri

- **Memory**, most of all: the host is `gjs` + GTK3 here, which loads GNOME's
  JS engine and GObject introspection. Tauri's host is a small Rust binary.
  Expect the real figure **lower than 357 MB PSS but still above 216 MB**,
  because `WebKitWebProcess` dominates and is common to both. **The memory
  verdict should be re-taken under Tauri before it is treated as final.**
- **Injection**: `run_javascript` with a JSON string here vs Tauri's event emit
  and its own serialisation. §2.4's shape should hold; the absolute cost may not.
- **Window and compositing**: Tauri sets its own window flags and a custom
  protocol handler instead of `file://`.
- The Tauri code is written and committed (`app/src-tauri/`) but **has never
  been compiled**, so it may not build as-is.

## 3. What surprised me

1. **Frame delta measures nothing on a vsync-locked display.** My first matrix
   reported exactly 59.9 fps / 16.7 ms for every configuration — 150 endpoints
   and 1,000, bundling on and off, idle and 1,000 ev/s — because vsync caps the
   delta and there was headroom to spare. The matrix was worthless until I
   measured **work inside the draw calls** instead. Any future performance
   check on this view needs the same, or it will report 60 fps right up until it
   falls off a cliff.
2. **The naive host starves the renderer completely.** The first version of the
   probe drained the socket with blocking reads on the UI thread: **one frame in
   25 seconds**, while all 24,990 events arrived and were injected in 2 batches.
   The renderer was never the problem — the host was holding the thread. This is
   the single easiest way to fail this spike in the real App, and it is not a
   rendering question at all.
3. **The engine has far more headroom than the spike row assumes.** 4,070 live
   arcs and 2,000 endpoints at 1,000 events/s uses a sixth of the frame. The
   risk in this row was mispriced.
4. **Per-event IPC is slower than batching, by a lot** (§2.4), and 1 ms
   batching is already in the bad regime.
5. **Throttling the list is not a performance measure.** Rendering every event
   into the virtualized list costs 0.920 ms; throttling to one row per 3 s costs
   0.234 ms. Both are noise against 16.67 ms. `ui.event_rate_sec` earns its
   place for legibility, not for frames.
6. **A WebKitGTK webview costs 216 MB PSS before the App does anything.** That
   is 72% of the App's entire memory budget spent on having a window.
7. **I reported a memory failure that was not real, first time round.** The
   sampler summed `ps -eo rss,comm` by command name and quietly included three
   unrelated GNOME `gjs` processes and four stale mock agents: ~900 MB for a
   canvas page. Fixed by sampling only the probe's own process tree
   (`memsample.py`). The corrected numbers are still over budget, but by 1.2×,
   not 3×.

## 4. Scope consequence

### 4.1 `02-backend/01-agent-connections/agent-client` — the socket must not be read on the UI thread

Nothing in the spec says where the socket is read, and the obvious reading of
"the App connects to the socket" produced **1 frame in 25 seconds** (§3.2). Add
to the spec: the connection is read on its own thread (or with async I/O), and
events reach the webview **in batches on an interval, never one message per
event**, with the interval configurable and defaulted to about 16 ms. §2.4 is
the measured basis. This is the highest-value line in this write-up.

### 4.2 `globe` behavior 7 — the bundling threshold and the arc lifetime must be specified together

Behavior 4 fades an arc "a few seconds after it closes"; behavior 7 bundles
above **150 simultaneous arcs**. With the ~4 s lifetime used here, the threshold
is crossed at about **38 connections per second** — so at S2's measured desktop
rate of ~200 events/s there were **806 simultaneous arcs**, and at 1,000 ev/s
about 4,070. **Bundling was active in every run except the one that disabled
it.** Individual arcs, the thing behavior 4 describes in detail, are what a user
sees only on a very quiet machine.

That matters beyond performance: **H7 in `VALIDATION-PLAN.md` expects the Globe
to be the "aha" moment**, and what will actually be on screen most of the time
is a density ring, not arcs flowing to places. Either the threshold rises a lot
(it can afford to — bundling off cost only 0.64 ms more), or the arc lifetime
shortens, or the spec should say plainly that the density ring is the normal
view and design it as the hero state rather than the overflow state.

### 4.3 `event-stream-view` behavior 1 — say that the throttle is for reading, not for frames

Measured both ways, the difference is 0.9 ms against a 16.67 ms budget (§2.1).
The spec should state that `ui.event_rate_sec` exists so the list is legible,
and that correctness does not depend on it, so nobody later "optimises" by
raising it. Also worth stating: the phrase "at most one row per
`ui.event_rate_sec`" reads as one row per 3 seconds, which is what I
implemented; if events *per* second was meant, the name and the sentence
disagree and the default of 3 means something very different.

### 4.4 The S5 row and the frontend section budget — say RSS or PSS, and measure the floor

"App RSS < 300 MB" is ambiguous for a multi-process browser: WebKitGTK's three
processes share a large amount of mapped memory, so summing RSS counts the same
pages repeatedly (571 MB RSS vs 357 MB PSS for the same run). **The budget
should name PSS**, or name RSS and be raised to a number measured with a real
webview in it — because §2.3 shows **216 MB PSS before the App does anything**,
leaving ~85 MB. This is the same defect S2 found in the capture budget and S6 in
the pipeline budget: a number set without measuring the floor. Third time.

### 4.5 Performance checks on this view need work-per-frame, not fps

§3.1: fps is useless as a regression signal while there is headroom, because
vsync pins it. The section acceptance criteria should require the per-frame draw
cost against the 16.67 ms budget, which is also the only honest way to say
anything about a Pi without one in hand.

### 4.6 Honest limits of this spike

- **Not Tauri** (§2.6). Same engine, different host. The memory verdict in
  particular is provisional, and `app/src-tauri/` has never been compiled.
- **The globe is canvas 2D, not WebGL**, and that is the pessimistic renderer —
  a pass here means a WebGL implementation also passes, but a WebGL-specific
  cost (shader compilation, context loss) is untested.
- **The world geometry is a graticule stand-in, not bundled Natural Earth
  coastlines.** The real view strokes far more paths per frame, so the globe's
  true cost is **higher than 0.70 ms** and this is the number most likely to be
  optimistic. Re-measure with the real geometry before trusting the headroom.
- **No Pi**, so the 30 fps floor is unmeasured. Same gap as every other spike.
- **No GeoIP-missing case, no click-to-select, no `globe-panels`, no filter
  chips, no details panel, no `events.query`, no reconnect** (contract §6).
  Only `system.hello`, `geo.status`, `destinations.list`, `events.subscribe`.
- Synthetic events with evenly-spread destinations; real traffic concentrates on
  a few destinations, which would make the globe cheaper and the bundling
  threshold bite sooner.
- `performance.now()` resolution is **1 ms in WebKitGTK** and 0.1 ms in Blink,
  so sub-millisecond percentiles are coarse; the means in §2.1 are computed from
  running sums for that reason, and `timer_resolution_ms` is recorded per run.
- One display, one resolution (1440×900), one DPR. A 4K window would change the
  per-frame fill cost substantially.

## 5. What it would take to turn a fail into a pass

Only the memory mark is failing, and the frame budget has room to trade.

1. **Re-measure under real Tauri** before anything else — §2.6 expects a lower
   figure, and this needs the `libwebkit2gtk-4.1-dev` headers installed. It may
   land close to 300 MB on its own.
2. **The 10,000-row buffer is the App's own share.** Behavior 4's cap holds
   10,000 row objects plus ~4,000 arc records, which is most of the ~140 MB
   above the floor. Storing rows as a compact typed structure rather than
   objects, or lowering the cap, is an implementation fix with no user-visible
   cost — the list is virtualized, so nobody sees past the first few hundred.
3. **If it still misses, the budget is what moves** (§4.4), because 216 MB of
   the 300 is WebKitGTK existing and no amount of App work recovers it.

Nothing here threatens D-003. Tauri v2 + WebKitGTK renders this view with about
six times the headroom it needs; the open questions are memory accounting and a
design question about arcs (§4.2) that performance has nothing to do with.

## How to reproduce

```sh
# The mock Agent: newline-delimited JSON-RPC over a Unix socket. No deps.
cd mock-agent && cargo build --release && cd ..

# The engine that matters, over the real socket. Needs no root and no -dev
# packages: webkit2gtk-4.1's runtime and typelib are already installed.
./run-webkit.sh                 # the whole matrix -> logs/matrix-webkit.jsonl
SECS=90 ./run-webkit.sh         # longer runs

# One run by hand
./mock-agent/target/release/s5-mock-agent --socket /tmp/s5.sock --rate 1000 --endpoints 500 --dur 30 &
gjs webkit-probe.js "file://$PWD/app/dist/index.html?mode=native&endpoints=500&throttle=0&seconds=20" 20 /tmp/s5.sock 16

# Blink upper bound, and the in-page generator with no transport at all
./run-blink.sh

# Memory, over one process tree only
python3 memsample.py <pid> out.tsv 0.5

# Real Tauri, once libwebkit2gtk-4.1-dev is installed (NEVER BUILT YET)
cd app/src-tauri && cargo run --release -- --socket /tmp/s5.sock --emit-ms 16
```

Each run prints one `S5_SUMMARY {...}` line, and the socket runs add
`S5_BRIDGE {...}` from the host side so the page's event count can be checked
against what the host actually read.
