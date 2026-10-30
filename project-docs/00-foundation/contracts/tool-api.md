# Contract: Tool API

**Version:** 1.1.0 (1.1.0: `pairing.exchange` listed) · **Status:** Draft-frozen
**Used by:** 03-agent/12 (server), 03-agent/13 CLI, 02-backend/01 agent connections, 02-backend/02 AI engine, all App views

The one control path into an Agent (P4, D-011). Transport and framing are in
`app-agent-protocol.md`; this file defines the **methods**.

## 1. Core methods (JSON-RPC 2.0 method names)

| Method | Purpose |
|--------|---------|
| `system.hello` | handshake: protocol version, agent info, client role, capabilities |
| `tools.list` | list tool descriptors available to this client/actor |
| `tools.call` | call a tool (`ToolCall` → `ToolResult`) |
| `events.query` | query stored events: filter, time range, cursor, limit ≤ 1000 |
| `events.subscribe` / `events.unsubscribe` | live event stream with filter |
| `alerts.query` · `alerts.get` · `alerts.set_status` | alert access and triage |
| `alerts.subscribe` / `alerts.unsubscribe` | live alerts |
| `actions.plan` | submit a plan draft → validated plan with gates |
| `actions.confirm` | confirm one step (or all remaining non-destructive) |
| `actions.cancel` · `actions.pause` · `actions.resume` · `actions.retry_step` · `actions.skip_step` | plan control |
| `actions.get` · `actions.list` · `actions.subscribe` | plan status |
| `audit.query` | read audit log (read-only; no delete/edit method exists) |
| `system.status` | capture on/off, latency, module health, kill switch state, version |
| `system.ping` | keepalive / latency measurement |
| `pairing.exchange` | pre-auth, remote only, accepted only while a pairing code is active (auth-and-pairing §2) |

Everything else (module features) is a **tool** reached via `tools.call`,
so adding a module never changes this list.

## 2. Standard core tools (always present)

| Tool | Effect | Purpose |
|------|--------|---------|
| `system.modules` | read | list modules + health |
| `system.set_module_enabled` | write | enable/disable a module |
| `capture.pause` / `capture.resume` | write | global capture pause (prototype indicator) |
| `config.get` / `config.set` | read / write | config sections |
| `rules.list` · `rules.get` · `rules.validate` | read | rules |
| `rules.save` · `rules.set_enabled` · `rules.delete` | write / write / destructive | rules |
| `profiles.list` · `profiles.set_active` · `profiles.save` | read / write / write | execution profiles |
| `lookups.list` · `lookups.update` | read / write | IOC & allow lists |
| `ai.record` | write | App reports AI activity into the audit/event stream |
| `actions.report` | read | summarize a finished plan |
| `transfer.open` · `transfer.read_chunk` · `transfer.close` | read | stream large payloads (exports) in 1 MB chunks |

## 3. Filters (events.query / subscribe)

```json
{ "time": { "from": "2026-07-09T00:00:00Z", "to": "now" },
  "where": <Condition from rule-format.md §3>,
  "fields": ["@timestamp", "event.category", "process.name"],   // optional projection
  "limit": 200, "cursor": "opaque", "order": "desc" }
```

## 4. Subscriptions

- Server pushes JSON-RPC notifications: `events.push`, `alerts.push`,
  `actions.push`, `system.push`.
- Each push carries `subscription_id` and a batch (max 200 items / 100 ms).
- If a client is slow, the server drops oldest pending items for that
  subscription and sends `{ "dropped": n }` — it never blocks capture.

## 5. Actor identity

- The **connection** has an identity (local user or paired client) and a role
  (`owner` / `viewer`) — set by `auth-and-pairing.md`.
- Each request may declare an **acting actor** (`human`, `copilot`,
  `operator`, `coding_agent`) inside the identity. The Agent enforces
  `operator-permissions.md` for that actor type. A client cannot claim
  `human` confirmations for a request declared as AI in the same plan
  step — confirmations must arrive via `actions.confirm` with actor `human`.

## 6. Versioning

- `system.hello` returns `protocol: "1.0"` and supported minor features.
- Clients must refuse a major version they don't know, with a clear error.
