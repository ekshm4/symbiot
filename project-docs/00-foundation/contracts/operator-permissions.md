# Contract: Operator Permissions (AI and actor rules)

**Version:** 1.3.0 (1.1.0: suggestion tools for Copilot, §6 · 1.2.0: bookkeeping tool, §7 · 1.3.0: rebuild forbidden items and categories, §2 and §8) · **Status:** Draft-frozen
**Used by:** 03-agent/04 executor (enforces), 03-agent/12 (identifies actor), 02-backend/02 AI engine, 02-backend/03 coding runtime

Enforced **by the Agent**. The App also applies them in the UI for clarity,
but the Agent is the authority.

## 1. Matrix

| Actor | read tools | propose plans | write steps | destructive steps | confirm steps |
|-------|:---------:|:-------------:|:-----------:|:-----------------:|:-------------:|
| `human` | ✅ | ✅ | per profile | always confirm | ✅ |
| `remote_human` (owner) | ✅ | ✅ | per profile | always confirm | ✅ |
| `copilot` | ✅ | draft only (`plan.state=draft`) | ❌ | ❌ | ❌ |
| `operator` | ✅ | ✅ | always confirm* | always confirm | ❌ |
| `coding_agent` | ✅ (Agent tools, read) | ✅ | always confirm | always confirm | ❌ |
| `remote_operator` | ✅ if enabled | ✅ if enabled | always confirm | always confirm | ❌ |
| `rule` | — | suggestion only (in alert) | ❌ | ❌ | ❌ |
| `module` | — | ✅ (propose) | ❌ | ❌ | ❌ |
| `system` | internal only | — | — | — | — |

\* Exception: D-016 (proposed) — if the user enables it, `operator` may run
`kill_switch.engage` without confirmation under the stated conditions.

**AI never confirms.** Confirmation requires actor `human`/`remote_human`
through `actions.confirm`.

## 2. Forbidden to all AI actors (no profile can allow)

- `capture.pause`, `system.set_module_enabled` (disable), deleting rules,
  editing execution profiles, `profiles.set_active`
- changing `operator-permissions`, pairing, client revocation, remote-operator enable
- reading raw secret values (none are stored — P6 — but any future secret tool is AI-forbidden)
- `audit.*` write (no such tool exists; stated for completeness)
- anything that stops, uninstalls or updates `symbiotd`
- (added 1.3.0, rebuild) `traffic.enable_interception`, `destinations.set_verdict`,
  `routes.probe_now` and any `config.set` of `enrichment.routes.*`,
  `cloud.enable_source` / `cloud.disable_source`, `pairing.revoke_client`

## 3. Rate limits for AI actors

- Max 60 tool calls/minute per AI actor per connection.
- Max 5 open plans per AI actor.
- Exceeding returns `RATE_LIMITED`.

## 4. Audit

Every AI call records: actor type, model id, prompt reference id (App-side
id, not the prompt text), tool, args (redacted), result, duration.

## 5. Prompt-injection stance (P5)

The Agent does not trust any instruction embedded in tool outputs. The App's
AI layer must wrap tool outputs and captured content as data. If an AI
proposes a plan whose justification cites content from captured data, the
confirm UI shows that source explicitly.

## 6. Suggestion tools (added 1.1.0)

Copilot may call a small allowlist of **suggestion tools**. They write only
to suggestion stores that never change the system, events, labels, rules or
policies; a human must accept a suggestion for anything to happen.

| Tool | Store |
|------|-------|
| `ml.suggest_labels` | ML label suggestions (03-agent/11) |

Adding a tool to this list is a minor contract change.

## 7. Bookkeeping tool (added 1.2.0)

`ai.record` may be called with any AI actor type. It only appends an `ai`
event and an audit record describing the AI run; it cannot change the
system. It is how the App reports AI activity to each Agent (P9).

## 8. Categories for tools added in the rebuild (1.3.0)
| Tool | Category (action-schema §3) |
|------|-----------------------------|
| `destinations.set_verdict` | `policy_change` |
| `routes.probe_now` | `config_change` |
| `cloud.enable_source`, `cloud.disable_source` | `config_change` |
| `compliance.*`, `destinations.list/get`, `network.*`, `routes.status/get`, `cloud.list_sources/test_source` | `read` |

Sections that cite 1.2.0 remain valid: 1.3.0 only adds forbidden items and categories.
