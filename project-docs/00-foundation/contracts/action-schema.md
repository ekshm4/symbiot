# Contract: Action Schema (Plans, Steps, Profiles)

**Version:** 1.0.0 · **Status:** Draft-frozen
**Used by:** 03-agent/04 (executor, owner of state), 01-frontend/04 (confirm UI), 02-backend/02 (AI), 03-agent/13 (CLI confirm), 03-agent/08 (response tools)

Every change to a system happens as a **plan** of **steps**. Each step is
one tool call. This is PLAN → CONFIRM → EXECUTE.

## 1. Plan

| Field | Type | Notes |
|-------|------|-------|
| `plan.id` | ULID | |
| `plan.title` | string | plain, e.g. "Free up disk space, safely" |
| `plan.goal` | string | the original request, e.g. "clean up docker images older than 30 days" |
| `plan.created` | timestamp | |
| `plan.requested_by` | actor | see §4 |
| `plan.source` | enum | `user_request` · `alert` · `rule` · `copilot_draft` · `operator` · `canvas` · `remote` |
| `plan.alert_id` | ULID? | if created from an alert |
| `plan.profile` | string | execution profile active at creation |
| `plan.state` | enum | `draft` · `proposed` · `running` · `paused` · `completed` · `failed` · `cancelled` |
| `plan.steps` | Step[] | ordered, max 20 |
| `plan.reviewed_by_model` | string? | if a second model reviewed it (D-012) |

## 2. Step

| Field | Type | Notes |
|-------|------|-------|
| `step.id` | string | `s1`, `s2`, … |
| `step.index` | int | 1-based |
| `step.tool` | string | tool name from the registry |
| `step.args` | object | validated against the tool's input schema |
| `step.description` | string | plain: "delete 6 images — frees 4.2 GB" |
| `step.technical` | string | exact command/tool call shown in Pro view |
| `step.category` | enum | see §3 |
| `step.effect` | enum | `read` · `write` · `destructive` (copied from tool, may only be raised, never lowered) |
| `step.reversible` | bool | from tool |
| `step.undo` | `{tool, args}`? | how to reverse, if reversible |
| `step.gate` | enum | computed: `auto` · `confirm` · `denied` |
| `step.state` | enum | `pending` · `awaiting_confirm` · `confirmed` · `running` · `succeeded` · `failed` · `skipped` · `cancelled` · `denied` |
| `step.confirmation` | object? | `{by: actor, at, channel: app|cli|remote_app}` |
| `step.result` | object? | tool output (redacted), `exit_code`, `duration_ms` |
| `step.error` | object? | `{code, message}` |
| `step.dry_run_result` | object? | if dry run was executed |

## 3. Action categories (fixed set)

`read` · `file_write` · `file_delete` · `process_signal` · `process_kill` ·
`network_block` · `network_unblock` · `firewall_change` · `package_change` ·
`service_change` · `user_change` · `device_change` · `policy_change` ·
`config_change` · `model_change` · `capture_change` · `shell_exec` ·
`kill_switch`

## 4. Actor

```json
{ "type": "human|copilot|operator|coding_agent|rule|module|remote_human|remote_operator|system",
  "id": "stable id (client identity or module id)",
  "display": "Ek (this laptop)" ,
  "model": "only for AI actors: provider/model id" }
```

## 5. Execution profiles

A profile maps every category (§3) to `auto` · `confirm` · `denied`.

| Category | `read-only` | `routine-maintenance` | `full-control` |
|----------|:----------:|:---------------------:|:-------------:|
| read | auto | auto | auto |
| file_write | denied | confirm | confirm |
| file_delete | denied | confirm | confirm |
| process_signal | denied | confirm | confirm |
| process_kill | denied | confirm | confirm |
| network_block | denied | confirm | confirm |
| network_unblock | denied | confirm | confirm |
| firewall_change | denied | denied | confirm |
| package_change | denied | confirm | confirm |
| service_change | denied | confirm | confirm |
| user_change | denied | denied | confirm |
| device_change | denied | confirm | confirm |
| policy_change | denied | confirm | confirm |
| config_change | denied | confirm | confirm |
| model_change | denied | confirm | confirm |
| capture_change | denied | denied | confirm |
| shell_exec | denied | confirm | confirm |
| kill_switch | denied | confirm | confirm |

- Default profile on install: `routine-maintenance`.
- Custom profiles: clone a built-in, edit. Custom profiles may set `auto`
  for non-destructive write categories only. **`destructive` effect steps
  are always `confirm`** regardless of profile (P2), except D-016 when
  enabled.
- Profile check happens on the Agent. `step.gate` = strictest of
  (profile mapping, tool effect rule, operator-permissions rule).

## 6. Lifecycle

```
draft ─(submit)─► proposed ─(first step starts)─► running ─► completed
                     │                               │  ▲
                     │                               ▼  │
                     └───────(cancel)──────► cancelled  paused
                                                    failed
```

1. `actions.plan` validates every step; any `denied` step → plan rejected
   with the denied step named (the requester must route around it).
2. Steps execute strictly in order. A step with gate `confirm` waits in
   `awaiting_confirm`.
3. `actions.confirm` confirms **one step** (or `all_remaining_non_destructive:
   true` to confirm the rest of the non-destructive steps).
4. Failure of a step pauses the plan (`paused`) and waits for the human:
   retry, skip, or cancel.
5. Profile changes apply only to steps not yet run; pending steps re-evaluate.
6. Every state change emits an `action` event and an audit record.

## 7. Example (from the prototype)

```json
{
  "plan": {"id": "01J3…", "title": "Free up disk space, safely",
           "goal": "clean up docker images older than 30 days",
           "requested_by": {"type": "human", "id": "app:ek-laptop", "display": "Ek"},
           "source": "user_request", "profile": "routine-maintenance", "state": "running",
    "steps": [
      {"id": "s1", "index": 1, "tool": "container_watch.list_images",
       "args": {"unused_days": 30}, "description": "list images unused > 30 days",
       "category": "read", "effect": "read", "reversible": true, "gate": "auto", "state": "succeeded"},
      {"id": "s2", "index": 2, "tool": "container_watch.remove_images",
       "args": {"ids": ["…6 ids…"]}, "description": "delete 6 images — frees 4.2 GB",
       "category": "file_delete", "effect": "destructive", "reversible": false,
       "gate": "confirm", "state": "awaiting_confirm"},
      {"id": "s3", "index": 3, "tool": "health_probes.disk_usage",
       "args": {}, "description": "verify free space", "category": "read",
       "effect": "read", "reversible": true, "gate": "auto", "state": "pending"},
      {"id": "s4", "index": 4, "tool": "actions.report", "args": {},
       "description": "verify + report space freed", "category": "read",
       "effect": "read", "reversible": true, "gate": "auto", "state": "pending"}]}
}
```
