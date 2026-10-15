# Symbiot (code)

A local-first Linux security cockpit: the `symbiotd` Agent (Rust) and the
Tauri App (React + TypeScript + Vite). Plans, specs and contracts live in
`../symbiot-docs`, which is the source of truth.

Everything Symbiot captures stays on the machine it captured it from. There
is no account, no telemetry and no cloud by default — the status bar's
`127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE` is a statement about the
running process, not a slogan.

---

## Run it

Three terminals. The first two are the product; the third is the window.

### 1. The Agent

```bash
cd agent/symbiotd
cargo build --offline
./target/debug/symbiotd --dev
```

**Run it from `agent/symbiotd`.** The rule files are looked up at `rules/`
relative to the working directory, so starting it anywhere else loads **zero
rules** and raises no alerts. Check the startup line says:

```
symbiotd: 3 rules loaded
```

`--dev` puts the socket and the encrypted store under `/tmp/symbiot-dev`
instead of the system paths, and lets your own uid connect without the
`symbiot` group. Keep the path short: a Unix socket path over ~100 bytes
fails to bind with `SUN_LEN`.

### 2. The bridge

```bash
node tools/dev/bridge.mjs     # binds 127.0.0.1:5174
```

The App reaches the Agent's `actions.*`, `alerts.*` and `audit.query`
methods through this. It exists because the desktop app's own transport
(Tauri → `app/agent-client`) is **not wired yet** — see *Known gaps*.

It connects as `operator:dev-bridge`, which may **propose** a plan and may
**not confirm** one. So "Block it" opens the confirm dialog and the
confirmation is refused with `DENIED_BY_ACTOR`. That is deliberate: a browser
page reached over HTTP does not get to stand in for your consent.

### 3. The App

```bash
cd app
VITE_SYMBIOT_BRIDGE=http://127.0.0.1:5174 npm run app:dev   # desktop window
```

or, without building the Tauri shell (faster, and no webkit2gtk needed):

```bash
cd app
VITE_SYMBIOT_BRIDGE=http://127.0.0.1:5174 npm run dev       # http://localhost:5173
```

Give it about ten seconds after the Agent starts: the `/proc` poller needs a
cycle or two before the globe and the services tree have anything in them.

### Just the App, with no Agent at all

```bash
cd app && npm run dev
```

The screens fill with **demo data** so the design is judgeable with nothing
else running. It is labelled, not disguised: the machine pill reads
`demo data · no Agent`, the status bar still reads `OFFLINE`, and every
address in it is a documentation range (RFC 5737 `192.0.2.0/24`, RFC 3849
`2001:db8::/32`) that routes nowhere. Nothing in that mode is your traffic.

---

## What you should see

| Screen | What it shows |
| --- | --- |
| **Home** | The worst thing that is true, then the counts behind it. Leads with "Not connected" or "N things need you now" before "This machine is protected". |
| **Globe** | Every address this machine has talked to, from `/proc/net`. |
| **Services tree** | Every running process and what started it, from `/proc`. |
| **Core** | The pipeline every event passes through, with the per-source counts the Agent keeps. A stage it does not count says "not measured"; the design's on-device model is drawn OFF, because this build has none. |
| **River** | The last five minutes, one lane per event category, one dot per event at the time it happened. An alert's dot is a diamond on the event it cites. |
| **Event stream** | Everything captured, newest first, redacted before it was written. |
| **Alerts** | What the rules raised, with what to do about it. |
| **Plans** | Plan → confirm → execute. "Run next step" is the only path to `actions.confirm`, and the Agent refuses a non-human. |
| **Modules** | What is capturing (with the Agent's own note — eBPF or the `/proc` fallback) and the five switches `system.status` reports. Read-only: no tool changes them. |
| **Review & label** | The triage queue, writing through `alerts.set_status`. Nothing learns from the labels yet; the screen says so. |
| **Settings** | Appearance, AI endpoints, the model, import/export. The sidebar's foot, or <kbd>Ctrl</kbd>+<kbd>,</kbd>. |

Every other entry in the sidebar is a real screen that says what it is for and
what it is waiting on. A nav entry you cannot reach is worse than one that
explains itself.

### Giving the assistant a model

Settings → Endpoints → add one (Ollama on this machine is the default), then
**Find models**, then Settings → AI model → pick it and switch it on.

Nothing is sent anywhere until that switch is on. Plain `http://` is accepted
only for this machine and private LAN addresses; anything else must be HTTPS.
API keys are held for the session only — they are never written to disk and
never in an export.

If you point it at a hosted provider, the status bar stops claiming
"NOTHING LEAVES THIS MACHINE" and names the model instead. That is the point
of the badge.

---

## Tests

```bash
cd agent/symbiotd && cargo test --offline   # Agent
cd app && npm test                          # App
cd app && npx tsc --noEmit                  # types
```

**Stop any `symbiotd --dev` you left running first.** Two runtime tests spawn
their own daemon and SIGHUP it; a stray one competing for the box makes them
fail with nothing wrong in the code.

Gates, all honest about failing:

```bash
make gates                      # the three below
python3 tools/dev/check_tools.py      # every tool the App calls is served
python3 tools/dev/check_release.py    # the release checklist
python3 tools/dev/check_packaging.py  # version alignment, one-command release
```

---

## Layout

```
agent/symbiotd/     the Agent: capture, rules, alerts, the action executor
  rules/default.yaml  the rules that ship
app/                the Tauri App
  src/shell/          top bar, sidebar, view registry
  src/features/       home, visual (globe + tree), event stream, alerts, actions
  src/ui/             design tokens, primitives, icons
  src-tauri/          the desktop shell
tools/dev/          the bridge, the app launcher, the gate scripts
packaging/          licences, attribution, KNOWN-LIMITATIONS.md
```

The design system lives in `app/src/ui/tokens.css`. It has two layers: a raw
scale (`--gray-1…12`, the brand, the semantic triplets) and the aliases every
component uses (`--bg`, `--srf`, `--ink`, `--sp-3`). Components never name a
colour — a test enforces it — which is what lets the whole look change from
one file.

---

## Known gaps

Read `packaging/KNOWN-LIMITATIONS.md` for the full list. The ones that bite
while running it:

- **The desktop window needs the bridge.** Tauri → `app/agent-client` is not
  wired, so without `VITE_SYMBIOT_BRIDGE` the App runs on the testkit fake
  and shows demo data. Both adapters already take a plain
  `(method, params) => Promise<unknown>`, so closing it is one Tauri command
  forwarding a JSON-RPC call to the socket.
- **`response.block_ip` does not block.** It computes the `nft` rule, records
  it, and reports `applied: false` with the reason — changing the firewall
  needs privilege this build does not have. It says so on screen rather than
  claiming a block that did not happen.
- **No DNS and no GeoIP.** Destinations show addresses, not names, and the
  globe has no country names: DNS capture needs the kernel probe and no
  `.mmdb` ships.
- **Capture is a `/proc` poller, not a kernel probe.** A connection that opens
  and closes between two polls is never seen, and processes belonging to other
  users cannot be attributed without root.
- **Pausing capture is denied by the default profile.** `routine-maintenance`
  denies `capture_change` on purpose; switch to `full-control` to allow it.
