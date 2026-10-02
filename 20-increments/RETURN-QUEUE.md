# Return queue

**Status:** Proposed · ranked · re-ranked after every increment from charter-user evidence (`prompts/planning/pull-next-increment.md`).

Everything here is part of the product (D-064). Nothing was deleted. A group comes back when its trigger is met, not when it is next in a list. When a group is pulled, its specs are refreshed first (`prompts/planning/spec-refresh.md`), then it becomes an increment with the same frontend → backend → agent → integration order.

| Rank | Group | Specs | Behaviors | Comes back when |
|-----:|-------|------:|----------:|-----------------|
| 1 | Server attacks and emergency stop | 6 | 23 | ≥ 3 charter users run internet-facing servers and ask about logins, attacks or cutting the network |
| 2 | Malware and what changed | 14 | 85 | H1 stories involve something changed, installed or hidden on a machine |
| 3 | Developer protections | 6 | 26 | leaked-key or supply-chain stories in interviews |
| 4 | AI agent watcher and coding agent | 17 | 87 | H3 passes (moves to rank 1 if it is the strongest pain) |
| 5 | DNS and threat intelligence | 4 | 25 | users ask whether a domain or address is known to be bad |
| 6 | Containers and services | 4 | 17 | ≥ 3 users run Docker or long-running services on the watched servers |
| 7 | Team buyer needs | 10 | 60 | H9 passes and team leads name these as must-haves |
| 8 | Deep inspection and privacy | 12 | 63 | spike S7 passes and users ask what is inside the traffic |
| 9 | Hop path | 3 | 14 | D-045 accepted, spike S11 passes and users find routes useful in prototype tests |
| 10 | Devices | 2 | 13 | laptop users ask for USB control |
| 11 | Cloud sources | 2 | 12 | team leads ask for cloud audit in the same place |
| 12 | ML engine | 9 | 40 | rules alone measurably produce too much noise or miss real events |
| 13 | Canvas and extra views | 8 | 32 | users ask to see or automate their own flows |
| 14 | Media pipeline | 5 | 27 | last; only on clear, repeated demand |

## 1. Server attacks and emergency stop
**Comes back when:** ≥ 3 charter users run internet-facing servers and ask about logins, attacks or cutting the network

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/07-collection-modules/log-stream` | all |  |
| `01-frontend/10-module-detail-views/log-sources-view` | all |  |
| `03-agent/08-response-modules/kill-switch` | all |  |
| `01-frontend/01-ui-shell/status-bar` | 4 | remaining behaviors of a spec started in v1 |
| `03-agent/13-cli-and-packaging/commands` | 7 | remaining behaviors of a spec started in v1 |
| `99-integration/end-to-end-tests` | 5 | remaining behaviors of a spec started in v1 |

## 2. Malware and what changed
**Comes back when:** H1 stories involve something changed, installed or hidden on a machine

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/02-capture-core/ebpf-file` | all |  |
| `03-agent/02-capture-core/ebpf-syscall` | all |  |
| `03-agent/05-detection-modules/file-watch` | all |  |
| `03-agent/05-detection-modules/threat-scan` | all |  |
| `03-agent/05-detection-modules/kernel-watch` | all |  |
| `03-agent/08-response-modules/quarantine` | all |  |
| `03-agent/01-runtime/self-protection` | all |  |
| `03-agent/03-event-pipeline/mitre-tagging` | all |  |
| `01-frontend/01-ui-shell/agent-health-strip` | all |  |
| `01-frontend/10-module-detail-views/file-changes-view` | all |  |
| `01-frontend/10-module-detail-views/threat-scan-results` | all |  |
| `01-frontend/10-module-detail-views/kernel-watch-view` | all |  |
| `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` | all |  |
| `01-frontend/09-visual-views/services-tree` | 2–3, 7 | remaining behaviors of a spec started in v1 |

## 3. Developer protections
**Comes back when:** leaked-key or supply-chain stories in interviews

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/06-assessment-modules/secret-scan` | all |  |
| `03-agent/06-assessment-modules/dependency-scan` | all |  |
| `03-agent/07-collection-modules/cron-watch` | all |  |
| `01-frontend/10-module-detail-views/cron-history-view` | all |  |
| `01-frontend/03-user-layer/onboarding` | 4 | remaining behaviors of a spec started in v1 |
| `03-agent/13-cli-and-packaging/commands` | 4 | remaining behaviors of a spec started in v1 |

## 4. AI agent watcher and coding agent
**Comes back when:** H3 passes (moves to rank 1 if it is the strongest pain)

| Spec | Behaviors | Note |
|------|-----------|------|
| `02-backend/03-coding-runtime/coding-tools` | all |  |
| `02-backend/03-coding-runtime/git-integration` | all |  |
| `02-backend/03-coding-runtime/sandbox` | all |  |
| `02-backend/03-coding-runtime/workspace` | all |  |
| `01-frontend/06-terminal-and-coding-ui/terminal-blocks` | all |  |
| `01-frontend/06-terminal-and-coding-ui/diff-and-checkpoints` | all |  |
| `01-frontend/06-terminal-and-coding-ui/natural-language-routing` | all |  |
| `01-frontend/06-terminal-and-coding-ui/saved-commands-and-notebooks` | all |  |
| `02-backend/02-ai-engine/copilot` | 1–4 | drafts of rules, policies, labels and commands; behavior 6 moved to inc-1, behavior 5 to inc-2 (D-067) |
| `02-backend/02-ai-engine/operator` | all |  |
| `02-backend/02-ai-engine/multi-model` | all |  |
| `01-frontend/05-ai-ui/ai-activity-view` | all |  |
| `01-frontend/01-ui-shell/command-palette` | all |  |
| `02-backend/04-local-app-data/saved-commands-store` | all |  |
| `02-backend/04-local-app-data/ui-cache-and-checkpoints` | all |  |
| `03-agent/12-tool-api/mcp-bridge` | all |  |
| `99-integration/multi-agent-tests` | 6 | remaining behaviors of a spec started in v1 |

## 5. DNS and threat intelligence
**Comes back when:** users ask whether a domain or address is known to be bad

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/05-detection-modules/dns-watch` | all |  |
| `03-agent/05-detection-modules/threat-intel` | all |  |
| `01-frontend/10-module-detail-views/dns-watch-view` | all |  |
| `01-frontend/10-module-detail-views/threat-intel-lists` | all |  |

## 6. Containers and services
**Comes back when:** ≥ 3 users run Docker or long-running services on the watched servers

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/07-collection-modules/container-watch` | all |  |
| `03-agent/07-collection-modules/health-probes` | all |  |
| `01-frontend/10-module-detail-views/containers-view` | all |  |
| `03-agent/13-cli-and-packaging/commands` | 5 | remaining behaviors of a spec started in v1 |

## 7. Team buyer needs
**Comes back when:** H9 passes and team leads name these as must-haves

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/06-assessment-modules/vuln-check` | all |  |
| `03-agent/06-assessment-modules/config-check` | all |  |
| `03-agent/06-assessment-modules/compliance-mapping` | all |  |
| `03-agent/06-assessment-modules/system-map` | all |  |
| `01-frontend/08-feature-views/compliance-view` | all |  |
| `01-frontend/08-feature-views/modules-ui` | all |  |
| `01-frontend/08-feature-views/rules-ui` | all |  |
| `01-frontend/10-module-detail-views/system-inventory-view` | all |  |
| `01-frontend/11-settings/execution-profiles-ui` | all |  |
| `01-frontend/11-settings/storage-and-retention` | all |  |

## 8. Deep inspection and privacy
**Comes back when:** spike S7 passes and users ask what is inside the traffic

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/09-traffic-and-privacy/local-proxy` | all |  |
| `03-agent/09-traffic-and-privacy/tls-interception` | all |  |
| `03-agent/09-traffic-and-privacy/traffic-inspection` | all |  |
| `03-agent/09-traffic-and-privacy/header-policies` | all |  |
| `03-agent/09-traffic-and-privacy/doh-enforcement` | all |  |
| `01-frontend/08-feature-views/deep-inspection-consent` | all |  |
| `01-frontend/08-feature-views/traffic-inspector-ui` | all |  |
| `01-frontend/08-feature-views/privacy-policies-ui` | all |  |
| `01-frontend/08-feature-views/doh-settings-ui` | all |  |
| `01-frontend/08-feature-views/watched-apps-ui` | all |  |
| `01-frontend/01-ui-shell/status-bar` | 8 | remaining behaviors of a spec started in v1 |
| `99-integration/end-to-end-tests` | 8 | remaining behaviors of a spec started in v1 |

## 9. Hop path
**Comes back when:** D-045 accepted, spike S11 passes and users find routes useful in prototype tests

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/03-event-pipeline/hop-path-routes` | all |  |
| `01-frontend/11-settings/route-probing-settings` | all |  |
| `01-frontend/09-visual-views/globe-panels` | 6–7 | remaining behaviors of a spec started in v1 |

## 10. Devices
**Comes back when:** laptop users ask for USB control

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/08-response-modules/usb-guard` | all |  |
| `03-agent/02-capture-core/device-events` | all |  |

## 11. Cloud sources
**Comes back when:** team leads ask for cloud audit in the same place

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/07-collection-modules/cloud-integrations` | all |  |
| `01-frontend/11-settings/cloud-integrations-settings` | all |  |

## 12. ML engine
**Comes back when:** rules alone measurably produce too much noise or miss real events

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/11-ml-engine/anomaly-scoring` | all |  |
| `03-agent/11-ml-engine/dataset-gate-and-export` | all |  |
| `03-agent/11-ml-engine/label-store` | all |  |
| `03-agent/11-ml-engine/model-training` | all |  |
| `03-agent/11-ml-engine/model-versions` | all |  |
| `01-frontend/08-feature-views/ml-labeling-ui` | all |  |
| `03-agent/03-event-pipeline/rules-engine` | 6, 8 | remaining behaviors of a spec started in v1 |
| `01-frontend/09-visual-views/services-tree` | 4 | remaining behaviors of a spec started in v1 |
| `99-integration/end-to-end-tests` | 1 | remaining behaviors of a spec started in v1 |

## 13. Canvas and extra views
**Comes back when:** users ask to see or automate their own flows

| Spec | Behaviors | Note |
|------|-----------|------|
| `01-frontend/07-canvas-builder/component-palette` | all |  |
| `01-frontend/07-canvas-builder/drafted-commands` | all |  |
| `01-frontend/07-canvas-builder/node-detail-modal` | all |  |
| `01-frontend/07-canvas-builder/node-graph` | all |  |
| `01-frontend/07-canvas-builder/node-linking` | all |  |
| `01-frontend/09-visual-views/core` | all |  |
| `01-frontend/09-visual-views/river` | all |  |
| `01-frontend/01-ui-shell/navigation-and-tabs` | 3 | remaining behaviors of a spec started in v1 |

## 14. Media pipeline
**Comes back when:** last; only on clear, repeated demand

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/10-media-pipeline/audio-routing` | all |  |
| `03-agent/10-media-pipeline/device-access-log` | all |  |
| `03-agent/10-media-pipeline/video-effects` | all |  |
| `03-agent/10-media-pipeline/virtual-camera` | all |  |
| `01-frontend/08-feature-views/media-controls-ui` | all |  |
