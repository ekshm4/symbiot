# `tools/dev/` — development-only helpers

**Nothing here ships.** D-057 forbids demo code and fixtures in the package.

## `bridge.mjs`

Exposes a running `symbiotd`'s Unix socket over plain HTTP so the App can be
opened in a browser against the **real Agent**.

```sh
./agent/symbiotd/target/release/symbiotd --dev &
node tools/dev/bridge.mjs --socket /tmp/symbiot-dev/symbiotd.sock --port 5174
cd app && VITE_SYMBIOT_BRIDGE=http://127.0.0.1:5174 npm run dev
```

### Why it exists

The real App is a Tauri window whose Rust side owns the socket
(`app/agent-client`). Building Tauri needs `libwebkit2gtk-4.1-dev`, which is not
installable on every machine, and a browser cannot open a Unix socket at all.
Without this, the App's UI could only ever be seen against fakes — and "the
screens work" would rest on the mock being right.

### It is read-only, deliberately

`/status`, `/query` and `/events` only. There is no `tools.call` and no write
path. A bridge that could perform actions would be an unauthenticated hole in
P4's "one control path into an Agent", on a port with no authentication at all.
If you need to drive an action, use `symbiot` over the socket.

## Checking it works

```sh
./agent/symbiotd/target/release/symbiotd --dev &
cd app && npm run check:bridge
```

`check:bridge` starts and stops the bridge itself, so the only thing it needs
running is the Agent; if none is listening it prints how to start one and exits
non-zero **before any check runs**, because a suite that silently skips what it
cannot do reports "0 failed" having tested nothing. `SYMBIOT_DEV_DIR` points it
at an Agent started elsewhere, `SYMBIOT_BRIDGE_PORT` moves the bridge.

30 checks against the real Agent, in two halves.

**Through the bridge** (11) — the App's screens' own code path: status, stored
events, a ULID whose timestamp decodes to now, the `events.query` limit, the
refusal to write, and live events arriving over SSE in order.

**Straight onto the socket** (19) — the four `agent-client` behaviours
increment 0 pulls, which the bridge *hides*: it performs `system.hello` for the
App and re-shapes everything into HTTP, so checking behaviours 1, 2, 4 and 5
through it would only ever prove the bridge works.

| Behaviour | Checked by observing |
|---|---|
| 1 handshake | `system.hello` agreeing `1.0` and naming the Agent; a method before hello as `NOT_AUTHENTICATED`; protocol `2.0` as `PROTOCOL_VERSION` |
| 2 methods mapped | `system.status`, `tools.list`, `events.query` → `{items, cursor}`, `events.subscribe`, `tools.call` reaching `system.modules` **as a tool** while the same name as a top-level method is `NOT_FOUND`, and `INVALID_ARGS`/`NOT_FOUND` surviving the round trip |
| 4 batching | a burst of 12 processes arriving as `events.push` batches carrying `subscription`, `items` and `dropped`, at least one batch holding more than one event, none over the 200 cap |
| 5 deadline | an **unterminated** frame to the real Agent — `toolapi.rs` reads with `BufReader::lines()`, so the bytes arrive and are never dispatched — and a peer that accepts and says nothing; both `TIMEOUT` at their deadline, with a control request answering inside the same deadline so a too-short deadline cannot masquerade as a pass |

`app/src/dev/bridgeAgent.ts` reads the stream with `fetch` and a streaming body
rather than `EventSource`, because that works in Node as well as a browser — so
this path can be tested outside one. `EventSource`-only code could not be.
