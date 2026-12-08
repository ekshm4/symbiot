# Decisions needed from Ek

A section cannot be handed to a build agent while it relies on a Proposed decision (`00-foundation/definition-of-ready.md`). Accept, amend or reject each one below in `00-foundation/decisions-log.md`.

**47 Proposed decisions.** New ones from the rebuild are marked.

| Decision | Title | Blocks (sections and specs that rely on it) |
|---|---|---|
| D-001 | Product name is "Symbiot" | — |
| D-015 | Supported platforms | `03-agent/01-runtime (section)`, `03-agent/01-runtime/process-and-privileges`, `03-agent/02-capture-core (section)`, `03-agent/13-cli-and-packaging (section)`, `03-agent/13-cli-and-packaging/install-and-service`, `99-integration (section)` |
| D-016 | Kill Switch and the Operator | `01-frontend/04-action-confirm-ui (section)`, `03-agent/04-action-executor (section)`, `03-agent/04-action-executor/destructive-actions`, `03-agent/08-response-modules (section)`, `03-agent/08-response-modules/kill-switch` |
| D-017 | No unattended auto-response | `01-frontend/04-action-confirm-ui (section)`, `01-frontend/10-module-detail-views (section)`, `01-frontend/11-settings (section)`, `01-frontend/11-settings/execution-profiles-ui`, `03-agent/04-action-executor (section)`, `03-agent/04-action-executor/destructive-actions` and 2 more |
| D-018 | Who can execute remotely | `01-frontend/02-connections-ui (section)`, `01-frontend/02-connections-ui/paired-devices-ui`, `02-backend/01-agent-connections (section)`, `03-agent/04-action-executor (section)`, `03-agent/12-tool-api (section)`, `03-agent/12-tool-api/remote-server` |
| D-019 | Coding agent sandbox | `02-backend/03-coding-runtime (section)`, `02-backend/03-coding-runtime/sandbox` |
| D-020 | Coding agent execution context | `01-frontend/06-terminal-and-coding-ui (section)`, `02-backend/03-coding-runtime (section)` |
| D-021 | Terminal lives in the App | `01-frontend/06-terminal-and-coding-ui (section)` |
| D-022 | AI runs in the App only (v1) | `01-frontend/05-ai-ui (section)`, `02-backend/02-ai-engine (section)`, `02-backend/02-ai-engine/model-adapter`, `03-agent/12-tool-api (section)`, `03-agent/12-tool-api/mcp-bridge`, `03-agent/13-cli-and-packaging (section)` |
| D-023 | Remote transport | `01-frontend/02-connections-ui (section)`, `02-backend/01-agent-connections (section)`, `03-agent/12-tool-api (section)`, `03-agent/12-tool-api/remote-server`, `99-integration (section)` |
| D-024 | Kill Switch keeps the control channel | `03-agent/08-response-modules (section)`, `03-agent/08-response-modules/kill-switch` |
| D-025 | Simple vs Pro | `01-frontend/01-ui-shell (section)`, `01-frontend/03-user-layer (section)`, `01-frontend/08-feature-views (section)` |
| D-026 | Coding agent in Simple mode | `01-frontend/04-action-confirm-ui (section)`, `01-frontend/04-action-confirm-ui/confirm-dialogs`, `01-frontend/06-terminal-and-coding-ui (section)`, `01-frontend/06-terminal-and-coding-ui/diff-and-checkpoints`, `02-backend/03-coding-runtime (section)`, `02-backend/03-coding-runtime/coding-tools` |
| D-027 | Package installs | `02-backend/03-coding-runtime (section)`, `02-backend/03-coding-runtime/coding-tools`, `03-agent/06-assessment-modules (section)`, `03-agent/06-assessment-modules/dependency-scan` |
| D-028 | TLS interception | `01-frontend/08-feature-views (section)`, `01-frontend/08-feature-views/deep-inspection-consent`, `01-frontend/08-feature-views/watched-apps-ui`, `03-agent/09-traffic-and-privacy (section)`, `03-agent/09-traffic-and-privacy/tls-interception`, `03-agent/13-cli-and-packaging/install-and-service` and 1 more |
| D-029 | One detection output | `01-frontend/08-feature-views (section)`, `01-frontend/10-module-detail-views (section)`, `03-agent/03-event-pipeline (section)`, `03-agent/03-event-pipeline/rules-engine`, `03-agent/11-ml-engine (section)` |
| D-030 | "The LLM never runs commands" reconciled with agentic control | `01-frontend/04-action-confirm-ui (section)`, `01-frontend/04-action-confirm-ui/confirm-dialogs`, `01-frontend/07-canvas-builder (section)`, `02-backend/02-ai-engine (section)`, `02-backend/02-ai-engine/ai-runtime`, `03-agent/04-action-executor (section)` |
| D-031 | Risk labels | `01-frontend/03-user-layer (section)`, `01-frontend/08-feature-views (section)`, `01-frontend/10-module-detail-views (section)`, `03-agent/03-event-pipeline (section)` |
| D-032 | Encrypted storage | `01-frontend/11-settings (section)`, `01-frontend/11-settings/storage-and-retention`, `03-agent/01-runtime (section)`, `03-agent/01-runtime/encrypted-storage` |
| D-033 | Readable type scale | `01-frontend/01-ui-shell (section)` |
| D-034 | Content feeds are offline-capable and opt-in | `03-agent/03-event-pipeline (section)`, `03-agent/03-event-pipeline/enrichment`, `03-agent/05-detection-modules (section)`, `03-agent/05-detection-modules/threat-intel`, `03-agent/05-detection-modules/threat-scan`, `03-agent/06-assessment-modules (section)` and 1 more |
| D-035 | Greenfield `tech.md` mode | — |
| D-037 | All alerts come from rules or ML | `03-agent/03-event-pipeline (section)`, `03-agent/03-event-pipeline/rules-engine`, `03-agent/05-detection-modules (section)`, `03-agent/06-assessment-modules (section)`, `03-agent/07-collection-modules (section)`, `03-agent/11-ml-engine (section)` |
| D-038 | Media work runs in a per-user helper | `03-agent/10-media-pipeline (section)` |
| D-039 | Firewall backend is nftables | `03-agent/08-response-modules (section)`, `03-agent/08-response-modules/response`, `03-agent/09-traffic-and-privacy (section)`, `03-agent/13-cli-and-packaging/install-and-service`, `99-integration (section)` |
| D-040 | Vulnerability data source is OSV | `03-agent/06-assessment-modules (section)`, `03-agent/06-assessment-modules/dependency-scan`, `03-agent/06-assessment-modules/vuln-check` |
| D-042 | LLM calls run in the App's Rust side | `01-frontend/05-ai-ui (section)`, `02-backend/02-ai-engine (section)` |
| D-043 | App test stack | `01-frontend/01-ui-shell (section)` |
| D-045 (new) | Opt-in route probing (hop paths) | `01-frontend/09-visual-views (section)`, `01-frontend/09-visual-views/globe`, `01-frontend/09-visual-views/globe-panels`, `01-frontend/11-settings (section)`, `01-frontend/11-settings/route-probing-settings`, `03-agent/03-event-pipeline (section)` and 1 more |
| D-046 (new) | Single-machine compliance mapping | `01-frontend/08-feature-views (section)`, `01-frontend/08-feature-views/compliance-view`, `03-agent/06-assessment-modules (section)`, `03-agent/06-assessment-modules/compliance-mapping` |
| D-047 (new) | Opt-in cloud audit sources | `01-frontend/11-settings (section)`, `01-frontend/11-settings/cloud-integrations-settings`, `03-agent/07-collection-modules (section)`, `03-agent/07-collection-modules/cloud-integrations` |
| D-050 (new) | Local saved commands and notebooks instead of Warp Drive | `01-frontend/06-terminal-and-coding-ui (section)`, `01-frontend/06-terminal-and-coding-ui/saved-commands-and-notebooks`, `02-backend/04-local-app-data (section)`, `02-backend/04-local-app-data/saved-commands-store` |
| D-051 (new) | Every Agent tool has a screen or is marked palette-only | — |
| D-057 | Three demo levels; demo code never ships | — |
| D-058 | Limits on the Ops Agent | — |
| D-059 | Principles have a priority order | — |
| D-060 | No specials | — |
| D-061 | Scope is frozen only after the prototype is tested | — |
| D-062 | v1 primary persona | — |
| D-063 | Build by increments, frontend → backend → agent inside each | — |
| D-064 | Phased scope | — |
| D-065 | Spec library and increments | — |
| D-066 | One prompts folder | — |
| D-067 | A global assistant, available from every screen | `01-frontend/05-ai-ui/assistant-panel` |
| D-068 | The agent adapts to the model | `01-frontend/05-ai-ui/assistant-panel`, `02-backend/02-ai-engine/llm-providers`, `02-backend/02-ai-engine/model-adapter` |
| D-069 | Design handoff from Claude Design | — |
| D-070 | Color roles: teal is the brand, pink is only the alarm | — |

## Settled in the rebuild

| Decision | Status |
|---|---|
| D-044 — Documentation order: frontend → backend → agent | Accepted · 2026-09-29 |
| D-048 — Central manager, fleet management and clustering | Rejected · 2026-09-29 (reaffirms D-005) |
| D-049 — Warp Drive-style cloud sync of commands and notebooks | Rejected · 2026-09-29 |
| D-052 — Windows and macOS Agents | Superseded for Windows by D-071. macOS deferred until after v1. |
| D-071 — Phased Windows x64 port | Accepted · 2026-12-08 |

## Suggested order

1. Platform and safety basics that most sections rely on: D-015 (platforms), D-017 (no unattended auto-response), D-030, D-032, D-042.
2. The App shape: D-021, D-022, D-025, D-026, D-041, D-043.
3. Network and privacy: D-028 (TLS interception) before the Deep Inspection Console; D-045 (route probing) after a privacy review.
4. Scope additions from the rebuild: D-046 (compliance), D-047 (cloud sources), D-050 (local saved commands), D-051 (tool coverage rule).

**Accept first:** the planning decisions from Wave 1 and Pass A shape everything else. They are D-059 (principle order), D-061 (scope frozen after testing), D-062 (persona), D-063 (increments; frontend → backend → agent), D-064 (phased scope; amends D-014), D-065 (spec library + increments) and D-066 (prompts folder).
