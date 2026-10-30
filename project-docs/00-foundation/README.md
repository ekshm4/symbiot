# 00-foundation — Foundation for Every Build Agent

This folder is the single source of truth that every other section builds on.
Frontend (`01-frontend/`), backend (`02-backend/`) and Agent (`03-agent/`) sections never
depend on each other directly — they depend only on what is written here.

## Read order

| # | File | Who must read it |
|---|------|------------------|
| 1 | `vision.md` | everyone |
| 2 | `principles.md` | everyone |
| 3 | `glossary.md` | everyone |
| 4 | `architecture.md` | everyone |
| 5 | `tech-stack.md` | everyone |
| 6 | `decisions-log.md` | everyone |
| 7 | `contracts/*` | only the contracts your section's `SECTION.md` lists |
| 8 | `design/*` | App builders |
| 9 | `mocks/*` | the mocks your section's `SECTION.md` lists |
| 10 | `plain-language-guide.md` | anyone writing user-facing text |
| 11 | `spec-template.md`, `definition-of-ready.md`, `agent-handoff-guide.md` | planning agent |
| 12 | `reference-map.md` | **planning agent only** — build agents never read it |
| 13 | `diagrams/` | everyone — data path, control path, Agent lifecycle, App backend, AI action flow |
| 14 | `AGENT-VS-WAZUH.md` | planning agent and owner — what Symbiot keeps, changes and drops |
| 15 | `CHANGES-rebuild.md` | everyone picking up after the rebuild |

## Contracts index

| Contract | Version | Used by |
|----------|---------|---------|
| `contracts/event-schema.md` | 1.1.0 | Agent (all), App (views) |
| `contracts/alert-schema.md` | 1.0.0 | Agent pipeline, App user layer |
| `contracts/action-schema.md` | 1.0.0 | Agent executor, App confirm UI, AI layer |
| `contracts/rule-format.md` | 1.0.0 | Agent pipeline, App rules UI |
| `contracts/module-interface.md` | 1.1.0 | Agent runtime + all Agent modules |
| `contracts/tool-schema.md` | 1.0.0 | Everyone |
| `contracts/tool-api.md` | 1.1.0 | Agent tool API, App, AI layer, CLI |
| `contracts/app-agent-protocol.md` | 1.0.0 | Agent tool API, App connection manager |
| `contracts/auth-and-pairing.md` | 1.0.0 | Agent tool API, App connection manager, CLI |
| `contracts/operator-permissions.md` | 1.3.0 | Agent executor, App AI layer |
| `contracts/llm-provider-interface.md` | 1.0.0 | App AI layer |
| `contracts/storage-api.md` | 1.1.0 | Agent runtime + modules |
| `contracts/config-schema.md` | 1.0.0 | Agent runtime, App settings |
| `contracts/workspace-schema.md` | 1.0.0 | App coding agent |
| `contracts/terminal-protocol.md` | 1.0.0 | App coding agent, App UI shell |
| `contracts/ml-dataset-and-model.md` | 1.0.0 | Agent ML engine, App labeling UI |
| `contracts/proxy-policy-format.md` | 1.0.0 | Agent traffic & privacy, App privacy UI |
| `contracts/agent-internal-interfaces.md` | 1.0.0 | every Agent section (added Batch 2) |
| `contracts/app-feature-interface.md` | 1.0.0 | every App section (added Batch 3) |

## Contract change rule

Contracts are **frozen** once a build agent starts work against them.
A build agent that needs a contract change stops and returns the request to
the planning agent. Changes use semantic versioning:

- **patch** (1.0.x): wording/clarification, no shape change
- **minor** (1.x.0): additive, optional fields only — old code keeps working
- **major** (x.0.0): breaking — every dependent section must be re-checked

Every change is recorded in `decisions-log.md`.
