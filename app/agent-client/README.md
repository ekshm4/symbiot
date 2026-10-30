# `agent-client`

The App's side of the Agent connection —
`02-backend/01-agent-connections/agent-client`.

Increment 0 subset: behaviours **1, 2, 4 and 5** over the **local Unix socket**.

| Behaviour | Here |
|---|---|
| 1 — handshake, refuse unknown protocol major | `AgentClient::connect` |
| 2 — methods map 1:1 to Tool API, error `code` preserved | `status`, `tools`, `query_events`, `subscribe_events`, `call` |
| 4 — subscriptions batched ≤ 200 items or every 100 ms, `dropped` passed through | `PushBatcher` |
| 5 — timeout at the tool's `timeout_ms` + 5 s, code `TIMEOUT` | `AgentClient::request` |

Behaviours 3 (`confirm` always actor `human`), 6 (re-subscribe and backfill by
`after_sequence`) and 7 (no TLS material in the webview) belong to later
increments.

## No Tauri, deliberately

This crate has **no Tauri or webview dependency**, and the Tauri command layer
will wrap it rather than live in it. That is partly so it builds and tests here
at all — the Tauri shell needs `libwebkit2gtk-4.1-dev`, which is not installable
on this machine — but mostly because it makes behaviour 7 *structural*: a webview
cannot be handed a key by code that has no way to reach one. A rule enforced by
the dependency graph does not need anyone to remember it.

## Tests

```sh
cargo build --release --offline --manifest-path tools/mocks/mock-agent/Cargo.toml
cargo test --offline --manifest-path app/agent-client/Cargo.toml
```

Six integration tests drive the real `mock-agent` over a real socket, including
the negative paths: a limit over 1000 refused as `INVALID_ARGS`, an
unimplemented method as `NOT_FOUND`, an unknown subscription as `NOT_FOUND`, a
request that outlives its deadline as `TIMEOUT`, and a connection the Agent
closes failing its waiters promptly instead of letting them sit until timeout.

One note on behaviour 5 that the tests had to learn: the deadline is
`tool_timeout + a fixed 5 s grace`, so **no** `tool_timeout` can produce a
timeout until the delay exceeds 5 s. A test injecting 3 s of latency never times
out however small the tool timeout is — that is the spec working as written, and
it means 5 s is the floor on noticing a silent Agent.
