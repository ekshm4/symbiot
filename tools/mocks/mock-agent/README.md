# `mock-agent`

A fake Symbiot Agent, so every App section can be built and tested with **no
real Agent, no root and no eBPF** (`00-foundation/mocks/mock-agent.md`).

It speaks `app-agent-protocol.md` v1 — newline-delimited JSON-RPC 2.0 over a
Unix socket — and replays a fixture scenario.

```sh
cargo build --release
./target/release/mock-agent --scenario quiet_day --speed 60
```

## Scope

This is the **increment 0 subset** (`20-increments/inc-0-walking-skeleton`
step 0), not the whole mock. Implemented:

| Method | Notes |
|---|---|
| `system.hello` | handshake; no other method is accepted first |
| `system.status` | capture state, latency, modules, drops, version |
| `system.ping` | keepalive |
| `tools.list` | registry loaded from `tools/fixtures/tools/*.json` |
| `events.query` | time range, limit ≤ 1000, cursor, `order` |
| `events.subscribe` / `events.unsubscribe` | pushes `events.push` notifications |

**Not implemented yet** (later increments): `tools.call`, the whole
`alerts.*`, `actions.*` and `audit.*` surface, the plan lifecycle,
`operator-permissions.md` enforcement, TCP transport, and the `transfer.*`
chunking. Calling one returns a JSON-RPC error with
`data.code = "NOT_FOUND"` rather than pretending to work — see
`mock-agent.md` "must not do": no real detection logic, and nothing that
silently fakes a capability the App would then rely on.

## Flags

| Flag | Default | Meaning |
|---|---|---|
| `--socket <path>` | `/tmp/symbiot-mock.sock` | Unix socket to listen on |
| `--fixtures <dir>` | `tools/fixtures` | fixture root |
| `--scenario <name>` | `quiet_day` | scenario under `scenarios/` |
| `--speed <1..100>` | `1` | replay speed multiplier |
| `--role owner\|viewer` | `owner` | role returned by `system.hello` |
| `--latency <ms>` | `0` | added to every response (fault injection) |
| `--drop-after <sec>` | off | close every connection after N seconds |
| `--slow-subscriber` | off | push one event per batch, 250 ms apart |
| `--once` | off | serve a single connection then exit (for tests) |

## Why it refuses to guess

The spec says a mock must not contain real detection logic. The sharper rule
this one follows is that it must not **imply** a capability it does not have:
an unimplemented method is an error, never an empty success, because an empty
success is what teaches the App to depend on something that was never built.
