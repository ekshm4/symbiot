# Contract: Tool Schema

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** everyone

A tool is one typed capability. Humans (App/CLI), Copilot, Operator, Coding
Agent and remote clients all use tools. The schema is MCP-compatible so the
same registry can be exposed to external AI clients (03-agent/12 mcp-bridge).

## 1. Descriptor

| Field | Type | Req | Notes |
|-------|------|-----|-------|
| `name` | string | ✅ | `<namespace>.<verb_object>`, snake_case, e.g. `file_watch.add_path` |
| `title` | string | ✅ | plain, e.g. "Watch a folder" |
| `description` | string | ✅ | plain, one or two sentences — what it does and when to use it |
| `technical` | string | ✅ | precise technical description |
| `input_schema` | JSON Schema | ✅ | draft 2020-12, `additionalProperties: false` |
| `output_schema` | JSON Schema | ✅ | |
| `effect` | enum | ✅ | `read` · `write` · `destructive` |
| `category` | enum | ✅ | action category (action-schema §3) |
| `reversible` | bool | ✅ | |
| `undo_tool` | string? | if reversible write | |
| `idempotent` | bool | ✅ | |
| `timeout_ms` | int | ✅ | default 30000, max 600000 |
| `actors` | enum[] | ✅ | subset of actor types allowed to call it at all |
| `remote` | bool | ✅ | may be called over a remote connection |
| `streams` | bool | ❌ | output streams (progress/log lines) |
| `dry_run` | bool | ✅ | supports `dry_run: true` |
| `since` | string | ✅ | Agent version that introduced it |

## 2. Naming

- Namespace = module id or core area: `system`, `events`, `alerts`,
  `actions`, `audit`, `rules`, `config`, `capture`, `ml`, `ai`, and each
  module id (`file_watch`, `kill_switch`, …).
- Verbs: `list_`, `get_`, `search_`, `add_`, `remove_`, `set_`, `enable_`,
  `disable_`, `run_`, `start_`, `stop_`, `block_`, `unblock_`, `explain_`.

## 3. Calls and results

```json
// ToolCall
{ "tool": "response.block_ip",
  "args": { "ip": "91.207.4.18", "duration": "24h" },
  "dry_run": false,
  "actor": { "type": "human", "id": "app:ek-laptop" },
  "plan": { "id": "01J3…", "step": "s1" },   // required for write/destructive
  "reason": "Alert 01J2Z7QA… — unknown server" }

// ToolResult
{ "ok": true,
  "output": { "rule_id": "fw-17", "expires": "2026-07-10T19:59:03Z" },
  "undo": { "tool": "response.unblock_ip", "args": { "rule_id": "fw-17" } },
  "duration_ms": 41,
  "redactions": [] }

// ToolError
{ "ok": false,
  "error": { "code": "DENIED_BY_PROFILE", "message": "…", "retryable": false } }
```

Error codes: `INVALID_ARGS` · `NOT_FOUND` · `DENIED_BY_PROFILE` ·
`DENIED_BY_ACTOR` · `NEEDS_CONFIRMATION` · `NEEDS_PLAN` · `TIMEOUT` ·
`MODULE_DISABLED` · `MODULE_FAILED` · `CONFLICT` · `INTERNAL` ·
`REMOTE_NOT_ALLOWED` · `RATE_LIMITED`

## 4. Rules

1. `read` tools may be called directly (no plan).
2. `write` and `destructive` tools **must** carry a `plan` reference; calls
   without one fail with `NEEDS_PLAN`. The executor is the only component
   that invokes them.
3. A tool's `effect` is a promise: a `read` tool that changes state is a bug.
4. Tool output is redacted before return.
5. Every call (success or failure) writes one audit record.
6. Descriptions are written for both a non-coder and an LLM — they are what
   the AI reads to pick tools.

## 5. Example descriptor

```json
{
  "name": "kill_switch.engage",
  "title": "Cut off the internet (panic mode)",
  "description": "Blocks all outgoing traffic except the allowlist. Use when data may be leaving the machine. You can turn it off with one click.",
  "technical": "Installs nftables rules dropping egress except allowlist (loopback, paired Apps, resolver, ssh).",
  "input_schema": {"type": "object", "properties": {"reason": {"type": "string"}}, "additionalProperties": false},
  "output_schema": {"type": "object", "properties": {"engaged_at": {"type": "string"}, "allowlist": {"type": "array"}}},
  "effect": "write", "category": "kill_switch", "reversible": true,
  "undo_tool": "kill_switch.release", "idempotent": true, "timeout_ms": 5000,
  "actors": ["human", "operator", "remote_human"], "remote": true,
  "dry_run": true, "since": "0.1.0"
}
```
