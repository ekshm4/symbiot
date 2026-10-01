# Symbiot — Full Documentation Set (rebuilt)

**See everything. Share nothing.** A local-first security and observability
cockpit for Linux, agentic throughout: the breadth of a mature host-security
agent (Wazuh territory — file integrity, malware, vulnerabilities, hardening,
compliance, logs, containers, inventory, response), a Wireshark-style view of
what every app sends, and a Warp-style terminal with a coding agent — plain
language first, technical truth always one click away.

This set is spec-only: every feature is a `product.md` (what/why, testable
behavior, plain language) plus a `tech.md` (greenfield plan, one named test
per behavior), following `00-foundation/spec-template.md`. Any build agent
can implement a section cold from that section plus the `00-foundation`
contracts it names.

## Layout (reading order: frontend → backend → agent, D-044)

| Folder | What | Sections | Specs | Behaviors / tests |
|--------|------|---------:|------:|------:|
| `00-foundation/` | vision, principles, decisions, **contracts**, design tokens, mocks, diagrams, Wazuh mapping | — | — | — |
| `01-frontend/` | the App's screens (React) — start with `DESIGN-BRIEF.md` | 11 | 59 | 338 |
| `02-backend/` | the App's Rust side: Agent connections, AI engine, coding runtime, local data | 4 | 17 | 91 |
| `03-agent/` | `symbiotd` + CLI — Wazuh agent and manager in one daemon, in build order | 13 | 71 | 463 |
| `70-discovery/` | **before building:** opportunity assessment, personas, charter users, interview and test scripts, demo and prototype build, feasibility spikes, validation gate | — | — | — |
| `80-go-to-market/` | trust documents now; positioning, scope, pricing and launch after the validation gate | — | — | — |
| `90-operations/` | the Ops Agent: automated project tasks with approval gates | — | — | — |
| `99-integration/` | wiring, end-to-end and multi-agent tests, packaging, release | 1 | 5 | 33 |
| | | **29** | **152** | **925** |

122 specs come from the original set (all kept); 30 are new in the rebuild.
The Agent exposes 170 tools, and every one is called by a screen or marked
palette-only (`COVERAGE.md` §5).

## Where things stand (Wave 1, 2026-10-01)
Discovery comes before building (D-061). `70-discovery/` holds the 6–8 week
plan to test whether Symbiot is valuable, usable, buildable and viable with
real charter users. The specs below don't change until that gate passes.
Start with `70-discovery/README.md`.

## Start here
1. `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`
2. `00-foundation/diagrams/README.md` — five Mermaid diagrams of how it works
3. `00-foundation/AGENT-VS-WAZUH.md` — what the Agent is, compared with Wazuh
4. `01-frontend/DESIGN-BRIEF.md` — the whole App, screen by screen, for Claude Design
5. Your section's `SECTION.md`, then the contracts and mocks it names, then each spec in build order

`00-foundation/agent-handoff-guide.md` has the kickoff prompt for build agents.

## Before implementation
- **`DECISIONS-NEEDED.md`** lists every Proposed decision and which sections it blocks.
- **`COVERAGE.md`** maps every original file to its new place and shows tool coverage.
- **`00-foundation/CHANGES-rebuild.md`** and **`CHANGES-wave1.md`** list everything that changed.
- **`tools/docs/check_docs.py`** checks the whole set (paths, behaviors vs tests, decisions, sections); CI runs it on every change.

## Build order
Reading order is not build order. `00-foundation` contracts and mocks come
first; then `03-agent/*`, `02-backend/*` and `01-frontend/*` build in
parallel against mocks; `99-integration` wires the real parts together last.

## File tree

```
symbiot-docs/
├── README.md
├── SECURITY.md
├── COVERAGE.md
├── DECISIONS-NEEDED.md
├── 00-foundation/
│   ├── AGENT-VS-WAZUH.md
│   ├── CHANGES-batch2.md
│   ├── CHANGES-batch3.md
│   ├── CHANGES-rebuild.md
│   ├── CHANGES-wave1.md
│   ├── README.md
│   ├── agent-handoff-guide.md
│   ├── architecture.md
│   ├── decisions-log.md
│   ├── definition-of-ready.md
│   ├── glossary.md
│   ├── plain-language-guide.md
│   ├── principles.md
│   ├── reference-map.md
│   ├── spec-template.md
│   ├── tech-stack.md
│   ├── vision.md
│   ├── archive/
│   │   ├── 02-connection-manager-SECTION-before-split.md
│   │   ├── 05-ai-layer-SECTION-before-split.md
│   │   ├── 06-coding-agent-SECTION-before-split.md
│   │   ├── agent-README-original.md
│   │   ├── app-README-original.md
│   │   └── top-README-original.md
│   ├── contracts/
│   │   ├── action-schema.md
│   │   ├── agent-internal-interfaces.md
│   │   ├── alert-schema.md
│   │   ├── app-agent-protocol.md
│   │   ├── app-feature-interface.md
│   │   ├── auth-and-pairing.md
│   │   ├── config-schema.md
│   │   ├── event-schema.md
│   │   ├── llm-provider-interface.md
│   │   ├── ml-dataset-and-model.md
│   │   ├── module-interface.md
│   │   ├── operator-permissions.md
│   │   ├── proxy-policy-format.md
│   │   ├── rule-format.md
│   │   ├── storage-api.md
│   │   ├── terminal-protocol.md
│   │   ├── tool-api.md
│   │   ├── tool-schema.md
│   │   └── workspace-schema.md
│   ├── design/
│   │   ├── component-library.md
│   │   ├── design-tokens.md
│   │   └── motion-and-states.md
│   ├── diagrams/
│   │   ├── 01-agent-data-path.mmd
│   │   ├── 02-agent-control-path.mmd
│   │   ├── 03-agent-lifecycle.mmd
│   │   ├── 04-app-backend.mmd
│   │   ├── 05-operator-flow.mmd
│   │   └── README.md
│   └── mocks/
│       ├── fixtures.md
│       ├── mock-agent.md
│       ├── mock-app-client.md
│       ├── mock-llm.md
│       └── mock-module-host.md
├── 01-frontend/
│   ├── DESIGN-BRIEF.md
│   ├── README.md
│   ├── 01-ui-shell/
│   │   ├── agent-health-strip/  (NEW)
│   │   ├── command-palette/
│   │   ├── design-system-components/
│   │   ├── navigation-and-tabs/
│   │   ├── status-bar/  (UPDATED)
│   │   ├── ui-state-architecture/
│   │   └── window-and-titlebar/
│   ├── 02-connections-ui/
│   │   ├── connection-health/
│   │   ├── paired-devices-ui/  (NEW)
│   │   └── project-switcher/
│   ├── 03-user-layer/
│   │   ├── alert-cards/
│   │   ├── details-view/
│   │   ├── event-stream-view/
│   │   ├── onboarding/
│   │   ├── plain-summaries/
│   │   └── risk-levels/
│   ├── 04-action-confirm-ui/
│   │   ├── audit-viewer/
│   │   ├── confirm-dialogs/
│   │   └── plan-view/
│   ├── 05-ai-ui/
│   │   ├── ai-activity-view/
│   │   └── model-settings-ui/
│   ├── 06-terminal-and-coding-ui/
│   │   ├── diff-and-checkpoints/
│   │   ├── natural-language-routing/
│   │   ├── saved-commands-and-notebooks/  (NEW)
│   │   └── terminal-blocks/
│   ├── 07-canvas-builder/
│   │   ├── component-palette/
│   │   ├── drafted-commands/
│   │   ├── node-detail-modal/
│   │   ├── node-graph/
│   │   └── node-linking/
│   ├── 08-feature-views/
│   │   ├── compliance-view/  (NEW)
│   │   ├── deep-inspection-consent/  (NEW)
│   │   ├── doh-settings-ui/  (NEW)
│   │   ├── media-controls-ui/  (UPDATED)
│   │   ├── ml-labeling-ui/  (UPDATED)
│   │   ├── modules-ui/  (UPDATED)
│   │   ├── privacy-policies-ui/  (UPDATED)
│   │   ├── rules-ui/
│   │   ├── traffic-inspector-ui/
│   │   └── watched-apps-ui/  (NEW)
│   ├── 09-visual-views/
│   │   ├── core/
│   │   ├── globe/  (UPDATED)
│   │   ├── globe-panels/  (NEW)
│   │   ├── river/
│   │   └── services-tree/  (UPDATED)
│   ├── 10-module-detail-views/
│   │   ├── blocks-and-quarantine-vault/  (NEW)
│   │   ├── containers-view/  (NEW)
│   │   ├── cron-history-view/  (NEW)
│   │   ├── dns-watch-view/  (NEW)
│   │   ├── file-changes-view/  (NEW)
│   │   ├── kernel-watch-view/  (NEW)
│   │   ├── log-sources-view/  (NEW)
│   │   ├── system-inventory-view/  (NEW)
│   │   ├── threat-intel-lists/  (NEW)
│   │   └── threat-scan-results/  (NEW)
│   └── 11-settings/
│       ├── cloud-integrations-settings/  (NEW)
│       ├── execution-profiles-ui/  (NEW)
│       ├── route-probing-settings/  (NEW)
│       └── storage-and-retention/  (NEW)
├── 02-backend/
│   ├── README.md
│   ├── 01-agent-connections/
│   │   ├── agent-client/
│   │   └── agent-discovery-and-pairing/
│   ├── 02-ai-engine/
│   │   ├── ai-runtime/
│   │   ├── copilot/
│   │   ├── explain-this/
│   │   ├── llm-providers/
│   │   ├── model-router/
│   │   ├── multi-model/
│   │   ├── operator/
│   │   ├── privacy-guard/
│   │   └── prompt-injection-defense/
│   ├── 03-coding-runtime/
│   │   ├── coding-tools/
│   │   ├── git-integration/
│   │   ├── sandbox/
│   │   └── workspace/
│   └── 04-local-app-data/
│       ├── saved-commands-store/  (NEW)
│       └── ui-cache-and-checkpoints/  (NEW)
├── 03-agent/
│   ├── AGENT-LIFECYCLE.md
│   ├── README.md
│   ├── 01-runtime/
│   │   ├── config-system/
│   │   ├── encrypted-storage/
│   │   ├── health-and-metrics/
│   │   ├── module-loader/
│   │   ├── process-and-privileges/
│   │   └── self-protection/
│   ├── 02-capture-core/
│   │   ├── device-events/
│   │   ├── ebpf-dns/
│   │   ├── ebpf-file/
│   │   ├── ebpf-network/
│   │   ├── ebpf-process/
│   │   ├── ebpf-syscall/
│   │   ├── performance-budget/
│   │   └── redaction/
│   ├── 03-event-pipeline/
│   │   ├── enrichment/
│   │   ├── event-queue/
│   │   ├── hop-path-routes/  (NEW)
│   │   ├── known-destinations-cache/  (NEW)
│   │   ├── mitre-tagging/
│   │   ├── normalization/
│   │   ├── process-network-rollup/  (NEW)
│   │   └── rules-engine/
│   ├── 04-action-executor/
│   │   ├── audit-log/
│   │   ├── destructive-actions/
│   │   ├── dry-run/
│   │   ├── execution-profiles/
│   │   └── plan-confirm-execute/
│   ├── 05-detection-modules/
│   │   ├── dns-watch/
│   │   ├── file-watch/
│   │   ├── kernel-watch/
│   │   ├── threat-intel/
│   │   └── threat-scan/
│   ├── 06-assessment-modules/
│   │   ├── compliance-mapping/  (NEW)
│   │   ├── config-check/
│   │   ├── dependency-scan/
│   │   ├── secret-scan/
│   │   ├── system-map/
│   │   └── vuln-check/
│   ├── 07-collection-modules/
│   │   ├── cloud-integrations/  (NEW)
│   │   ├── container-watch/
│   │   ├── cron-watch/
│   │   ├── health-probes/
│   │   └── log-stream/
│   ├── 08-response-modules/
│   │   ├── kill-switch/
│   │   ├── quarantine/
│   │   ├── response/
│   │   └── usb-guard/
│   ├── 09-traffic-and-privacy/
│   │   ├── doh-enforcement/
│   │   ├── header-policies/
│   │   ├── local-proxy/
│   │   ├── tls-interception/
│   │   └── traffic-inspection/
│   ├── 10-media-pipeline/
│   │   ├── audio-routing/
│   │   ├── device-access-log/
│   │   ├── video-effects/
│   │   └── virtual-camera/
│   ├── 11-ml-engine/
│   │   ├── anomaly-scoring/
│   │   ├── dataset-gate-and-export/
│   │   ├── label-store/
│   │   ├── model-training/
│   │   └── model-versions/
│   ├── 12-tool-api/
│   │   ├── event-subscriptions/
│   │   ├── local-socket-server/
│   │   ├── mcp-bridge/
│   │   ├── pairing-and-auth/
│   │   ├── remote-server/
│   │   └── tool-registry/
│   └── 13-cli-and-packaging/
│       ├── cli-output-design/  (NEW)
│       ├── commands/
│       ├── headless-confirmations/
│       └── install-and-service/
├── 70-discovery/
│   ├── CHARTER-USERS.md
│   ├── DEMO-BUILD.md
│   ├── FEASIBILITY-SPIKES.md
│   ├── INTERVIEW-AND-TEST-GUIDE.md
│   ├── OPPORTUNITY-ASSESSMENT.md
│   ├── PERSONAS.md
│   ├── README.md
│   ├── VALIDATION-PLAN.md
│   ├── results/
│   │   ├── README.md
│   │   ├── rounds/
│   │   └── spikes/
│   └── templates/
│       ├── charter-agreement.md
│       └── session-notes.md
├── 80-go-to-market/
│   ├── README.md
│   └── trust/
│       ├── SECURITY-OVERVIEW.md
│       └── WHAT-LEAVES-YOUR-MACHINE.md
├── 90-operations/
│   ├── OPS-AGENT.md
│   ├── README.md
│   └── prompts/
│       ├── T1-build-runner.md
│       ├── T10-worry-list.md
│       ├── T2-docs-consistency.md
│       ├── T3-dor-lint.md
│       ├── T4-blocked-digest.md
│       ├── T5-feedback-triage.md
│       ├── T6-metrics-rollup.md
│       ├── T7-drafts.md
│       ├── T8-competitor-watch.md
│       └── T9-release-notes.md
├── 99-integration/
│   ├── SECTION.md
│   ├── agent-app-wiring/  (UPDATED)
│   ├── end-to-end-tests/  (UPDATED)
│   ├── multi-agent-tests/
│   ├── packaging/
│   └── release-checklist/
├── tools/
│   └── docs/
│       ├── check_docs.py
│       └── planned-paths.txt
└── .github/
    └── workflows/
        └── docs-check.yml
```

Every section folder also holds its `SECTION.md`; every spec folder holds
`product.md` and `tech.md`. (NEW) = added in the rebuild, (UPDATED) = changed.
`90-operations/reports/`, `feedback/` and `runs/` are created by the Ops Agent's first runs.

## Sources
- The standalone prototype (`Symbiot_App__standalone.html`) — every feature it shows is specced.
- Wazuh (`wazuh/wazuh` @ `6513e55`), Warp and Wireshark — clean-room references
  only, used by the planning agent via `00-foundation/reference-map.md`; no
  code or content copied. Build agents do not read that file.
