# Contract: App ↔ Agent Protocol

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/12, 03-agent/13, 02-backend/01, mocks

## 1. Framing

- JSON-RPC 2.0 messages, UTF-8, **newline-delimited** (one JSON object per
  line, no embedded newlines).
- Max message size 4 MB. Larger payloads (dataset export, model files) use
  the `transfer.*` tools which stream in chunks of 1 MB.
- Requests have integer or string `id`; notifications have none.

## 2. Local transport

| Item | Value |
|------|-------|
| Socket | `/run/symbiot/symbiotd.sock` |
| Permissions | `0660 root:symbiot` |
| Identity | `SO_PEERCRED` uid/gid; user must be in group `symbiot` |
| Role | local users in group `symbiot` = `owner` |

## 3. Remote transport (D-023, proposed)

| Item | Value |
|------|-------|
| Transport | TCP + TLS 1.3, mutual authentication (mTLS) |
| Port | 47443 (configurable); listener off until first pairing |
| Certificates | self-generated per Agent and per App at pairing; pinned (no public CA) |
| Alternative | same protocol through SSH local-forward or WireGuard |
| Keepalive | `system.ping` every 15 s; disconnect after 3 missed |

## 4. Handshake

```json
→ {"jsonrpc":"2.0","id":1,"method":"system.hello",
   "params":{"client":"symbiot-app","client_version":"0.1.0","protocol":"1.0",
             "features":["subscriptions","transfer"]}}
← {"jsonrpc":"2.0","id":1,"result":{
     "protocol":"1.0","agent":{"id":"7c0e…","hostname":"ek-laptop","version":"0.1.0"},
     "role":"owner","features":["subscriptions","transfer"],
     "remote_operator_enabled":false}}
```

No other method is accepted before `system.hello`.

## 5. Errors

JSON-RPC error object; `data.code` uses the tool error codes from
`tool-schema.md` §3, plus: `PROTOCOL_VERSION`, `NOT_AUTHENTICATED`,
`ROLE_FORBIDDEN`.

## 6. Reconnect

- App reconnects with backoff 1 s → 30 s max.
- After reconnect the App re-subscribes and fetches missed items with
  `events.query` from the last seen `event.sequence`.
