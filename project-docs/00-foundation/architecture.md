# Architecture

## 1. The two products

```
                ┌──────────────────────────── SYMBIOT APP (Tauri, user privileges) ─────────────────────────────┐
                │  UI shell · user layer · canvas · feature views · visual views                               │
                │  AI layer: Copilot · Operator · Coding Agent · model router · privacy guard                   │
                │  Terminal (PTY in App's Rust side, user privileges)                                            │
                │  Connection manager ──► one connection per Agent                                              │
                └───────────────┬──────────────────────────────────────┬───────────────────────────────────────┘
                                │ local: Unix socket                   │ remote: mTLS (paired)
                                ▼                                      ▼
┌──────────── SYMBIOT AGENT  symbiotd (this machine, root) ────┐   ┌── SYMBIOT AGENT (raspberry pi) ──┐   ┌── (VPS …) ──┐
│ Tool API ◄── CLI `symbiot`   ◄── MCP bridge (opt-in)          │   │ same binary, same Tool API        │   │             │
│   │                                                          │   └──────────────────────────────────┘   └─────────────┘
│   ▼                                                          │
│ Action executor (PLAN→CONFIRM→EXECUTE, profiles, audit)      │
│   ▲                                                          │
│ Modules ── detection · assessment · collection · response    │
│           traffic & privacy · media · ML engine              │
│   ▲  emit events / propose actions                           │
│ Event pipeline: queue → normalize → enrich → rules → alerts  │
│   ▲                                                          │
│ Capture core: eBPF (process, net, DNS, syscall, file) +      │
│               device events + redaction                      │
│ Runtime: module loader · config · encrypted storage ·         │
│          self-protection · health                             │
└──────────────────────────────────────────────────────────────┘
```

## 2. Responsibilities

| Concern | Agent | App |
|---------|:-----:|:---:|
| Capturing anything from the OS | ✅ | ❌ |
| Storing events, alerts, audit | ✅ | ❌ (cache only) |
| Detection (rules + ML scoring) | ✅ | ❌ |
| Executing system actions | ✅ | ❌ |
| Confirming actions (human click) | CLI only when headless | ✅ |
| Plain-language rendering | provides templates/fields | ✅ renders |
| LLM calls | ❌ (v1) | ✅ |
| Local cache, saved commands, checkpoints | ❌ | ✅ (`02-backend/04-local-app-data`) |
| Terminal / coding agent execution | ❌ | ✅ (user privileges, sandboxed) |
| Pairing with remote Agents | server side | client side |

**Hard rule:** the App never touches the OS for security features. Every
security capability goes through the Agent's Tool API. The only thing the App
executes itself is the user's own terminal and the coding agent, which run with
the user's normal privileges (see decisions D-020, D-021).

## 3. Data flow

1. **Capture** — eBPF probes and device/log sources produce raw observations.
2. **Redact** — secrets removed before anything is stored.
3. **Queue** — bounded, rate-limited (leaky bucket), drop policy recorded.
4. **Normalize** — into `event-schema` v1.
5. **Enrich** — GeoIP (local DB), IOC lists, process lineage, inventory joins.
6. **Store** — events written to encrypted storage.
7. **Detect** — rules engine + ML anomaly scoring → alerts and label candidates.
8. **Propose** — modules and rules may propose actions (never execute).
9. **Publish** — subscribers (App, CLI) receive events/alerts live.
10. **Act** — only via Tool API → executor → confirmation → execution → audit.

## 4. Trust boundaries

| Boundary | Protection |
|----------|-----------|
| Kernel ↔ Agent | eBPF programs verified by kernel; Agent is the only loader |
| Agent ↔ local clients | Unix socket `0660 root:symbiot` + `SO_PEERCRED` check |
| Agent ↔ remote App | mTLS with pinned certificates from pairing |
| App ↔ LLM | privacy guard: redaction + local/cloud labeling + per-call audit |
| Captured content ↔ AI | captured content always wrapped as data, never instructions |
| AI ↔ Agent | operator permissions enforced **by the Agent**, not by the App |
| Coding agent ↔ host | sandbox (D-019) + Agent watches it like any process |

Permissions are enforced on the Agent side. A compromised or buggy App must
not be able to exceed what its paired identity and actor type allow.

## 5. Process model

| Process | User | Notes |
|---------|------|-------|
| `symbiotd` | root (drops capabilities it does not need after eBPF load, see runtime spec) | systemd service |
| `symbiot` (CLI) | invoking user in group `symbiot` | short-lived |
| Symbiot App | desktop user | may be closed anytime |
| Terminal/coding sandbox | desktop user, sandboxed | child of App |
| Local proxy (traffic & privacy) | part of `symbiotd` or a child it supervises | only when enabled |

## 6. On-disk layout (Agent)

| Path | Contents |
|------|----------|
| `/etc/symbiot/symbiotd.toml` | Agent config |
| `/etc/symbiot/rules.d/` | user rules |
| `/etc/symbiot/policies.d/` | proxy policies |
| `/var/lib/symbiot/` | encrypted database, models, datasets, inventory |
| `/var/lib/symbiot/keys/` | storage key, TLS identity (0600 root) |
| `/run/symbiot/symbiotd.sock` | local Tool API socket |
| `/var/log/symbiot/` | Agent's own operational log (not events) |

## 7. On-disk layout (App)

| Path | Contents |
|------|----------|
| `~/.config/symbiot/app.toml` | App settings, UI prefs |
| `~/.config/symbiot/agents.toml` | paired Agents (no secrets) |
| OS keyring | pairing keys, cloud LLM API keys |
| `~/.local/share/symbiot/` | UI cache, workspace checkpoints |
| `~/.symbiot/exports/` | user dataset exports (prototype path kept) |

## 8. Why this shape

- Agent/App split: see D-004.
- One Tool API for all actors: principle P4, D-011.
- AI in App only (v1): D-022.
- No central manager: multiple Agents connect directly to one App (D-005).

## 9. Symbiot Agent vs Wazuh (added in the rebuild)

One `symbiotd` per machine does the job of a **Wazuh agent and a Wazuh manager
together**: it collects (FIM, rootkit/malware, inventory, config checks, logs,
Docker, response) *and* analyses (decode, enrich, rules, alerting,
vulnerability matching, storage, API). There is no manager, indexer or
cluster tier (D-005, D-048). The App is the viewer and controller; data stays
on each Agent. Full mapping: `AGENT-VS-WAZUH.md`.

## 10. Diagrams (added in the rebuild)

Mermaid sources in `diagrams/`: `01-agent-data-path.mmd`,
`02-agent-control-path.mmd`, `03-agent-lifecycle.mmd`, `04-app-backend.mmd`,
`05-operator-flow.mmd`. Each is described in `diagrams/README.md`.

## 11. Documentation layers (D-044)

| Folder | What | Runs where |
|--------|------|-----------|
| `01-frontend/` | the App's screens (React, webview) | desktop, user privileges |
| `02-backend/` | the App's Rust side (Agent clients, AI engine, coding runtime, local data) | desktop, user privileges |
| `03-agent/` | `symbiotd` and its CLI, in build order | each machine, root with dropped capabilities |
| `99-integration/` | wiring, e2e, packaging, release | CI and release |
