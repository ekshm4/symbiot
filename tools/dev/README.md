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
node tools/dev/bridge.mjs --socket /tmp/symbiot-dev/symbiotd.sock &
node --experimental-strip-types app/src/dev/bridge-check.ts
```

11 checks against the real Agent: status, stored events, a ULID whose timestamp
decodes to now, the `events.query` limit, the refusal to write, and live events
arriving over SSE in order.

`app/src/dev/bridgeAgent.ts` reads the stream with `fetch` and a streaming body
rather than `EventSource`, because that works in Node as well as a browser — so
this path can be tested outside one. `EventSource`-only code could not be.
