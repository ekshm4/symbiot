# Coverage

Proof that nothing from the original spec set was lost, what was added, and that every Agent tool has a screen.

## 1. Section aliases (old ID → new location)

Old IDs still appear in some prose and mean the same section.

| Old ID | New location |
|---|---|
| `agent/01-runtime` (`agent/01`) | `03-agent/01-runtime` |
| `agent/02-capture-core` (`agent/02`) | `03-agent/02-capture-core` |
| `agent/03-event-pipeline` (`agent/03`) | `03-agent/03-event-pipeline` |
| `agent/04-action-executor` (`agent/04`) | `03-agent/04-action-executor` |
| `agent/05-detection-modules` (`agent/05`) | `03-agent/05-detection-modules` |
| `agent/06-assessment-modules` (`agent/06`) | `03-agent/06-assessment-modules` |
| `agent/07-collection-modules` (`agent/07`) | `03-agent/07-collection-modules` |
| `agent/08-response-modules` (`agent/08`) | `03-agent/08-response-modules` |
| `agent/09-traffic-and-privacy` (`agent/09`) | `03-agent/09-traffic-and-privacy` |
| `agent/10-media-pipeline` (`agent/10`) | `03-agent/10-media-pipeline` |
| `agent/11-ml-engine` (`agent/11`) | `03-agent/11-ml-engine` |
| `agent/12-tool-api` (`agent/12`) | `03-agent/12-tool-api` |
| `agent/13-cli` (`agent/13`) | `03-agent/13-cli-and-packaging` |
| `app/01-ui-shell` (`app/01`) | `01-frontend/01-ui-shell` |
| `app/02-connection-manager` (`app/02`) | split: `01-frontend/02-connections-ui` (screens) + `02-backend/01-agent-connections` (Rust side) |
| `app/03-user-layer` (`app/03`) | `01-frontend/03-user-layer` |
| `app/04-action-confirm-ui` (`app/04`) | `01-frontend/04-action-confirm-ui` |
| `app/05-ai-layer` (`app/05`) | split: `01-frontend/05-ai-ui` (screens) + `02-backend/02-ai-engine` (Rust side) |
| `app/06-coding-agent` (`app/06`) | split: `01-frontend/06-terminal-and-coding-ui` (screens) + `02-backend/03-coding-runtime` (Rust side) |
| `app/07-canvas-builder` (`app/07`) | `01-frontend/07-canvas-builder` |
| `app/08-feature-views` (`app/08`) | `01-frontend/08-feature-views` |
| `app/09-visual-views` (`app/09`) | `01-frontend/09-visual-views` |
| `00-shared` | `00-foundation` |
| `99-integration` | `99-integration` |

## 2. Every original spec (122) → new path

| Original | New | Status |
|---|---|---|
| `99-integration/agent-app-wiring` | `99-integration/agent-app-wiring` | updated |
| `99-integration/end-to-end-tests` | `99-integration/end-to-end-tests` | updated |
| `99-integration/multi-agent-tests` | `99-integration/multi-agent-tests` | moved |
| `99-integration/packaging` | `99-integration/packaging` | moved |
| `99-integration/release-checklist` | `99-integration/release-checklist` | moved |
| `agent/01-runtime/config-system` | `03-agent/01-runtime/config-system` | moved |
| `agent/01-runtime/encrypted-storage` | `03-agent/01-runtime/encrypted-storage` | moved |
| `agent/01-runtime/health-and-metrics` | `03-agent/01-runtime/health-and-metrics` | moved |
| `agent/01-runtime/module-loader` | `03-agent/01-runtime/module-loader` | moved |
| `agent/01-runtime/process-and-privileges` | `03-agent/01-runtime/process-and-privileges` | moved |
| `agent/01-runtime/self-protection` | `03-agent/01-runtime/self-protection` | moved |
| `agent/02-capture-core/device-events` | `03-agent/02-capture-core/device-events` | moved |
| `agent/02-capture-core/ebpf-dns` | `03-agent/02-capture-core/ebpf-dns` | moved |
| `agent/02-capture-core/ebpf-file` | `03-agent/02-capture-core/ebpf-file` | moved |
| `agent/02-capture-core/ebpf-network` | `03-agent/02-capture-core/ebpf-network` | moved |
| `agent/02-capture-core/ebpf-process` | `03-agent/02-capture-core/ebpf-process` | moved |
| `agent/02-capture-core/ebpf-syscall` | `03-agent/02-capture-core/ebpf-syscall` | moved |
| `agent/02-capture-core/performance-budget` | `03-agent/02-capture-core/performance-budget` | moved |
| `agent/02-capture-core/redaction` | `03-agent/02-capture-core/redaction` | moved |
| `agent/03-event-pipeline/enrichment` | `03-agent/03-event-pipeline/enrichment` | moved |
| `agent/03-event-pipeline/event-queue` | `03-agent/03-event-pipeline/event-queue` | moved |
| `agent/03-event-pipeline/mitre-tagging` | `03-agent/03-event-pipeline/mitre-tagging` | moved |
| `agent/03-event-pipeline/normalization` | `03-agent/03-event-pipeline/normalization` | moved |
| `agent/03-event-pipeline/rules-engine` | `03-agent/03-event-pipeline/rules-engine` | moved |
| `agent/04-action-executor/audit-log` | `03-agent/04-action-executor/audit-log` | moved |
| `agent/04-action-executor/destructive-actions` | `03-agent/04-action-executor/destructive-actions` | moved |
| `agent/04-action-executor/dry-run` | `03-agent/04-action-executor/dry-run` | moved |
| `agent/04-action-executor/execution-profiles` | `03-agent/04-action-executor/execution-profiles` | moved |
| `agent/04-action-executor/plan-confirm-execute` | `03-agent/04-action-executor/plan-confirm-execute` | moved |
| `agent/05-detection-modules/dns-watch` | `03-agent/05-detection-modules/dns-watch` | moved |
| `agent/05-detection-modules/file-watch` | `03-agent/05-detection-modules/file-watch` | moved |
| `agent/05-detection-modules/kernel-watch` | `03-agent/05-detection-modules/kernel-watch` | moved |
| `agent/05-detection-modules/threat-intel` | `03-agent/05-detection-modules/threat-intel` | moved |
| `agent/05-detection-modules/threat-scan` | `03-agent/05-detection-modules/threat-scan` | moved |
| `agent/06-assessment-modules/config-check` | `03-agent/06-assessment-modules/config-check` | moved |
| `agent/06-assessment-modules/dependency-scan` | `03-agent/06-assessment-modules/dependency-scan` | moved |
| `agent/06-assessment-modules/secret-scan` | `03-agent/06-assessment-modules/secret-scan` | moved |
| `agent/06-assessment-modules/system-map` | `03-agent/06-assessment-modules/system-map` | moved |
| `agent/06-assessment-modules/vuln-check` | `03-agent/06-assessment-modules/vuln-check` | moved |
| `agent/07-collection-modules/container-watch` | `03-agent/07-collection-modules/container-watch` | moved |
| `agent/07-collection-modules/cron-watch` | `03-agent/07-collection-modules/cron-watch` | moved |
| `agent/07-collection-modules/health-probes` | `03-agent/07-collection-modules/health-probes` | moved |
| `agent/07-collection-modules/log-stream` | `03-agent/07-collection-modules/log-stream` | moved |
| `agent/08-response-modules/kill-switch` | `03-agent/08-response-modules/kill-switch` | moved |
| `agent/08-response-modules/quarantine` | `03-agent/08-response-modules/quarantine` | moved |
| `agent/08-response-modules/response` | `03-agent/08-response-modules/response` | moved |
| `agent/08-response-modules/usb-guard` | `03-agent/08-response-modules/usb-guard` | moved |
| `agent/09-traffic-and-privacy/doh-enforcement` | `03-agent/09-traffic-and-privacy/doh-enforcement` | moved |
| `agent/09-traffic-and-privacy/header-policies` | `03-agent/09-traffic-and-privacy/header-policies` | moved |
| `agent/09-traffic-and-privacy/local-proxy` | `03-agent/09-traffic-and-privacy/local-proxy` | moved |
| `agent/09-traffic-and-privacy/tls-interception` | `03-agent/09-traffic-and-privacy/tls-interception` | moved |
| `agent/09-traffic-and-privacy/traffic-inspection` | `03-agent/09-traffic-and-privacy/traffic-inspection` | moved |
| `agent/10-media-pipeline/audio-routing` | `03-agent/10-media-pipeline/audio-routing` | moved |
| `agent/10-media-pipeline/device-access-log` | `03-agent/10-media-pipeline/device-access-log` | moved |
| `agent/10-media-pipeline/video-effects` | `03-agent/10-media-pipeline/video-effects` | moved |
| `agent/10-media-pipeline/virtual-camera` | `03-agent/10-media-pipeline/virtual-camera` | moved |
| `agent/11-ml-engine/anomaly-scoring` | `03-agent/11-ml-engine/anomaly-scoring` | moved |
| `agent/11-ml-engine/dataset-gate-and-export` | `03-agent/11-ml-engine/dataset-gate-and-export` | moved |
| `agent/11-ml-engine/label-store` | `03-agent/11-ml-engine/label-store` | moved |
| `agent/11-ml-engine/model-training` | `03-agent/11-ml-engine/model-training` | moved |
| `agent/11-ml-engine/model-versions` | `03-agent/11-ml-engine/model-versions` | moved |
| `agent/12-tool-api/event-subscriptions` | `03-agent/12-tool-api/event-subscriptions` | moved |
| `agent/12-tool-api/local-socket-server` | `03-agent/12-tool-api/local-socket-server` | moved |
| `agent/12-tool-api/mcp-bridge` | `03-agent/12-tool-api/mcp-bridge` | moved |
| `agent/12-tool-api/pairing-and-auth` | `03-agent/12-tool-api/pairing-and-auth` | moved |
| `agent/12-tool-api/remote-server` | `03-agent/12-tool-api/remote-server` | moved |
| `agent/12-tool-api/tool-registry` | `03-agent/12-tool-api/tool-registry` | moved |
| `agent/13-cli/commands` | `03-agent/13-cli-and-packaging/commands` | moved |
| `agent/13-cli/headless-confirmations` | `03-agent/13-cli-and-packaging/headless-confirmations` | moved |
| `agent/13-cli/install-and-service` | `03-agent/13-cli-and-packaging/install-and-service` | moved |
| `app/01-ui-shell/command-palette` | `01-frontend/01-ui-shell/command-palette` | moved |
| `app/01-ui-shell/design-system-components` | `01-frontend/01-ui-shell/design-system-components` | moved |
| `app/01-ui-shell/navigation-and-tabs` | `01-frontend/01-ui-shell/navigation-and-tabs` | moved |
| `app/01-ui-shell/status-bar` | `01-frontend/01-ui-shell/status-bar` | updated |
| `app/01-ui-shell/ui-state-architecture` | `01-frontend/01-ui-shell/ui-state-architecture` | moved |
| `app/01-ui-shell/window-and-titlebar` | `01-frontend/01-ui-shell/window-and-titlebar` | moved |
| `app/02-connection-manager/agent-client` | `02-backend/01-agent-connections/agent-client` | moved |
| `app/02-connection-manager/agent-discovery-and-pairing` | `02-backend/01-agent-connections/agent-discovery-and-pairing` | moved |
| `app/02-connection-manager/connection-health` | `01-frontend/02-connections-ui/connection-health` | moved |
| `app/02-connection-manager/project-switcher` | `01-frontend/02-connections-ui/project-switcher` | moved |
| `app/03-user-layer/alert-cards` | `01-frontend/03-user-layer/alert-cards` | moved |
| `app/03-user-layer/details-view` | `01-frontend/03-user-layer/details-view` | moved |
| `app/03-user-layer/event-stream-view` | `01-frontend/03-user-layer/event-stream-view` | moved |
| `app/03-user-layer/onboarding` | `01-frontend/03-user-layer/onboarding` | moved |
| `app/03-user-layer/plain-summaries` | `01-frontend/03-user-layer/plain-summaries` | moved |
| `app/03-user-layer/risk-levels` | `01-frontend/03-user-layer/risk-levels` | moved |
| `app/04-action-confirm-ui/audit-viewer` | `01-frontend/04-action-confirm-ui/audit-viewer` | moved |
| `app/04-action-confirm-ui/confirm-dialogs` | `01-frontend/04-action-confirm-ui/confirm-dialogs` | moved |
| `app/04-action-confirm-ui/plan-view` | `01-frontend/04-action-confirm-ui/plan-view` | moved |
| `app/05-ai-layer/ai-activity-view` | `01-frontend/05-ai-ui/ai-activity-view` | moved |
| `app/05-ai-layer/ai-runtime` | `02-backend/02-ai-engine/ai-runtime` | moved |
| `app/05-ai-layer/copilot` | `02-backend/02-ai-engine/copilot` | moved |
| `app/05-ai-layer/explain-this` | `02-backend/02-ai-engine/explain-this` | moved |
| `app/05-ai-layer/llm-providers` | `02-backend/02-ai-engine/llm-providers` | moved |
| `app/05-ai-layer/model-router` | `02-backend/02-ai-engine/model-router` | moved |
| `app/05-ai-layer/model-settings-ui` | `01-frontend/05-ai-ui/model-settings-ui` | moved |
| `app/05-ai-layer/multi-model` | `02-backend/02-ai-engine/multi-model` | moved |
| `app/05-ai-layer/operator` | `02-backend/02-ai-engine/operator` | moved |
| `app/05-ai-layer/privacy-guard` | `02-backend/02-ai-engine/privacy-guard` | moved |
| `app/05-ai-layer/prompt-injection-defense` | `02-backend/02-ai-engine/prompt-injection-defense` | moved |
| `app/06-coding-agent/coding-tools` | `02-backend/03-coding-runtime/coding-tools` | moved |
| `app/06-coding-agent/diff-and-checkpoints` | `01-frontend/06-terminal-and-coding-ui/diff-and-checkpoints` | moved |
| `app/06-coding-agent/git-integration` | `02-backend/03-coding-runtime/git-integration` | moved |
| `app/06-coding-agent/natural-language-routing` | `01-frontend/06-terminal-and-coding-ui/natural-language-routing` | moved |
| `app/06-coding-agent/sandbox` | `02-backend/03-coding-runtime/sandbox` | moved |
| `app/06-coding-agent/terminal-blocks` | `01-frontend/06-terminal-and-coding-ui/terminal-blocks` | moved |
| `app/06-coding-agent/workspace` | `02-backend/03-coding-runtime/workspace` | moved |
| `app/07-canvas-builder/component-palette` | `01-frontend/07-canvas-builder/component-palette` | moved |
| `app/07-canvas-builder/drafted-commands` | `01-frontend/07-canvas-builder/drafted-commands` | moved |
| `app/07-canvas-builder/node-detail-modal` | `01-frontend/07-canvas-builder/node-detail-modal` | moved |
| `app/07-canvas-builder/node-graph` | `01-frontend/07-canvas-builder/node-graph` | moved |
| `app/07-canvas-builder/node-linking` | `01-frontend/07-canvas-builder/node-linking` | moved |
| `app/08-feature-views/media-controls-ui` | `01-frontend/08-feature-views/media-controls-ui` | updated |
| `app/08-feature-views/ml-labeling-ui` | `01-frontend/08-feature-views/ml-labeling-ui` | updated |
| `app/08-feature-views/modules-ui` | `01-frontend/08-feature-views/modules-ui` | updated |
| `app/08-feature-views/privacy-policies-ui` | `01-frontend/08-feature-views/privacy-policies-ui` | updated |
| `app/08-feature-views/rules-ui` | `01-frontend/08-feature-views/rules-ui` | moved |
| `app/08-feature-views/traffic-inspector-ui` | `01-frontend/08-feature-views/traffic-inspector-ui` | moved |
| `app/09-visual-views/core` | `01-frontend/09-visual-views/core` | moved |
| `app/09-visual-views/globe` | `01-frontend/09-visual-views/globe` | updated |
| `app/09-visual-views/river` | `01-frontend/09-visual-views/river` | moved |
| `app/09-visual-views/services-tree` | `01-frontend/09-visual-views/services-tree` | updated |

## 3. Other original files

| Original | New |
|---|---|
| `00-shared/CHANGES-batch2.md` | `00-foundation/CHANGES-batch2.md` |
| `00-shared/CHANGES-batch3.md` | `00-foundation/CHANGES-batch3.md` |
| `00-shared/README.md` | `00-foundation/README.md` |
| `00-shared/agent-handoff-guide.md` | `00-foundation/agent-handoff-guide.md` |
| `00-shared/architecture.md` | `00-foundation/architecture.md` |
| `00-shared/contracts/action-schema.md` | `00-foundation/contracts/action-schema.md` |
| `00-shared/contracts/agent-internal-interfaces.md` | `00-foundation/contracts/agent-internal-interfaces.md` |
| `00-shared/contracts/alert-schema.md` | `00-foundation/contracts/alert-schema.md` |
| `00-shared/contracts/app-agent-protocol.md` | `00-foundation/contracts/app-agent-protocol.md` |
| `00-shared/contracts/app-feature-interface.md` | `00-foundation/contracts/app-feature-interface.md` |
| `00-shared/contracts/auth-and-pairing.md` | `00-foundation/contracts/auth-and-pairing.md` |
| `00-shared/contracts/config-schema.md` | `00-foundation/contracts/config-schema.md` |
| `00-shared/contracts/event-schema.md` | `00-foundation/contracts/event-schema.md` |
| `00-shared/contracts/llm-provider-interface.md` | `00-foundation/contracts/llm-provider-interface.md` |
| `00-shared/contracts/ml-dataset-and-model.md` | `00-foundation/contracts/ml-dataset-and-model.md` |
| `00-shared/contracts/module-interface.md` | `00-foundation/contracts/module-interface.md` |
| `00-shared/contracts/operator-permissions.md` | `00-foundation/contracts/operator-permissions.md` |
| `00-shared/contracts/proxy-policy-format.md` | `00-foundation/contracts/proxy-policy-format.md` |
| `00-shared/contracts/rule-format.md` | `00-foundation/contracts/rule-format.md` |
| `00-shared/contracts/storage-api.md` | `00-foundation/contracts/storage-api.md` |
| `00-shared/contracts/terminal-protocol.md` | `00-foundation/contracts/terminal-protocol.md` |
| `00-shared/contracts/tool-api.md` | `00-foundation/contracts/tool-api.md` |
| `00-shared/contracts/tool-schema.md` | `00-foundation/contracts/tool-schema.md` |
| `00-shared/contracts/workspace-schema.md` | `00-foundation/contracts/workspace-schema.md` |
| `00-shared/decisions-log.md` | `00-foundation/decisions-log.md` |
| `00-shared/definition-of-ready.md` | `00-foundation/definition-of-ready.md` |
| `00-shared/design/component-library.md` | `00-foundation/design/component-library.md` |
| `00-shared/design/design-tokens.md` | `00-foundation/design/design-tokens.md` |
| `00-shared/design/motion-and-states.md` | `00-foundation/design/motion-and-states.md` |
| `00-shared/glossary.md` | `00-foundation/glossary.md` |
| `00-shared/mocks/fixtures.md` | `00-foundation/mocks/fixtures.md` |
| `00-shared/mocks/mock-agent.md` | `00-foundation/mocks/mock-agent.md` |
| `00-shared/mocks/mock-app-client.md` | `00-foundation/mocks/mock-app-client.md` |
| `00-shared/mocks/mock-llm.md` | `00-foundation/mocks/mock-llm.md` |
| `00-shared/mocks/mock-module-host.md` | `00-foundation/mocks/mock-module-host.md` |
| `00-shared/plain-language-guide.md` | `00-foundation/plain-language-guide.md` |
| `00-shared/principles.md` | `00-foundation/principles.md` |
| `00-shared/reference-map.md` | `00-foundation/reference-map.md` |
| `00-shared/spec-template.md` | `00-foundation/spec-template.md` |
| `00-shared/tech-stack.md` | `00-foundation/tech-stack.md` |
| `00-shared/vision.md` | `00-foundation/vision.md` |
| `99-integration/SECTION.md` | `99-integration/SECTION.md` |
| `README.md` | `00-foundation/archive/top-README-original.md` |
| `agent/01-runtime/SECTION.md` | `03-agent/01-runtime/SECTION.md` |
| `agent/02-capture-core/SECTION.md` | `03-agent/02-capture-core/SECTION.md` |
| `agent/03-event-pipeline/SECTION.md` | `03-agent/03-event-pipeline/SECTION.md` |
| `agent/04-action-executor/SECTION.md` | `03-agent/04-action-executor/SECTION.md` |
| `agent/05-detection-modules/SECTION.md` | `03-agent/05-detection-modules/SECTION.md` |
| `agent/06-assessment-modules/SECTION.md` | `03-agent/06-assessment-modules/SECTION.md` |
| `agent/07-collection-modules/SECTION.md` | `03-agent/07-collection-modules/SECTION.md` |
| `agent/08-response-modules/SECTION.md` | `03-agent/08-response-modules/SECTION.md` |
| `agent/09-traffic-and-privacy/SECTION.md` | `03-agent/09-traffic-and-privacy/SECTION.md` |
| `agent/10-media-pipeline/SECTION.md` | `03-agent/10-media-pipeline/SECTION.md` |
| `agent/11-ml-engine/SECTION.md` | `03-agent/11-ml-engine/SECTION.md` |
| `agent/12-tool-api/SECTION.md` | `03-agent/12-tool-api/SECTION.md` |
| `agent/13-cli/SECTION.md` | `03-agent/13-cli-and-packaging/SECTION.md` |
| `agent/README.md` | `00-foundation/archive/agent-README-original.md` |
| `app/01-ui-shell/SECTION.md` | `01-frontend/01-ui-shell/SECTION.md` |
| `app/02-connection-manager/SECTION.md` | `00-foundation/archive/02-connection-manager-SECTION-before-split.md` |
| `app/03-user-layer/SECTION.md` | `01-frontend/03-user-layer/SECTION.md` |
| `app/04-action-confirm-ui/SECTION.md` | `01-frontend/04-action-confirm-ui/SECTION.md` |
| `app/05-ai-layer/SECTION.md` | `00-foundation/archive/05-ai-layer-SECTION-before-split.md` |
| `app/06-coding-agent/SECTION.md` | `00-foundation/archive/06-coding-agent-SECTION-before-split.md` |
| `app/07-canvas-builder/SECTION.md` | `01-frontend/07-canvas-builder/SECTION.md` |
| `app/08-feature-views/SECTION.md` | `01-frontend/08-feature-views/SECTION.md` |
| `app/09-visual-views/SECTION.md` | `01-frontend/09-visual-views/SECTION.md` |
| `app/README.md` | `00-foundation/archive/app-README-original.md` |

(Each original `SECTION.md` of a split section is kept in `00-foundation/archive/`; new `SECTION.md` files were written for both halves.)

## 4. New in the rebuild

| Spec | Behaviors | Tests | Decision |
|---|--:|--:|---|
| `01-frontend/01-ui-shell/agent-health-strip` | 7 | 7 | — |
| `01-frontend/02-connections-ui/paired-devices-ui` | 6 | 6 | D-018 (Proposed) |
| `01-frontend/06-terminal-and-coding-ui/saved-commands-and-notebooks` | 7 | 7 | D-050 (Proposed) |
| `01-frontend/08-feature-views/compliance-view` | 6 | 6 | D-046 (Proposed) |
| `01-frontend/08-feature-views/deep-inspection-consent` | 6 | 6 | D-028 (Proposed) |
| `01-frontend/08-feature-views/doh-settings-ui` | 6 | 6 | — |
| `01-frontend/08-feature-views/watched-apps-ui` | 7 | 7 | D-028 (Proposed) |
| `01-frontend/09-visual-views/globe-panels` | 7 | 7 | D-045 (Proposed, hop chain only) |
| `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` | 6 | 6 | — |
| `01-frontend/10-module-detail-views/containers-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/cron-history-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/dns-watch-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/file-changes-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/kernel-watch-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/log-sources-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/system-inventory-view` | 5 | 5 | — |
| `01-frontend/10-module-detail-views/threat-intel-lists` | 6 | 6 | — |
| `01-frontend/10-module-detail-views/threat-scan-results` | 6 | 6 | — |
| `01-frontend/11-settings/cloud-integrations-settings` | 5 | 5 | D-047 (Proposed) |
| `01-frontend/11-settings/execution-profiles-ui` | 5 | 5 | D-017 (Proposed) |
| `01-frontend/11-settings/route-probing-settings` | 5 | 5 | D-045 (Proposed) |
| `01-frontend/11-settings/storage-and-retention` | 5 | 5 | D-032 (Proposed) |
| `02-backend/04-local-app-data/saved-commands-store` | 6 | 6 | D-050 (Proposed) |
| `02-backend/04-local-app-data/ui-cache-and-checkpoints` | 6 | 6 | — |
| `03-agent/03-event-pipeline/hop-path-routes` | 7 | 7 | D-045 (Proposed) |
| `03-agent/03-event-pipeline/known-destinations-cache` | 10 | 10 | D-006 |
| `03-agent/03-event-pipeline/process-network-rollup` | 7 | 7 | — |
| `03-agent/06-assessment-modules/compliance-mapping` | 6 | 6 | D-046 (Proposed) |
| `03-agent/07-collection-modules/cloud-integrations` | 7 | 7 | D-047 (Proposed) |
| `03-agent/13-cli-and-packaging/cli-output-design` | 8 | 8 | — |

New documents: `README.md`, `COVERAGE.md`, `DECISIONS-NEEDED.md`, `00-foundation/AGENT-VS-WAZUH.md`, `00-foundation/CHANGES-rebuild.md`, `00-foundation/diagrams/*`, `01-frontend/DESIGN-BRIEF.md`, `01-frontend/README.md`, `02-backend/README.md`, `03-agent/README.md`, `03-agent/AGENT-LIFECYCLE.md`, and `SECTION.md` for the new and split sections.

## 5. Tool coverage (D-051)

All 170 Agent tools, with the App specs that call them. Before the rebuild, 90 of 155 tools had no screen.

| Tool | Effect | Defined in | Called from |
|---|---|---|---|
| `actions.report` | read | `03-agent/04-action-executor/plan-confirm-execute` | `02-backend/01-agent-connections`, `02-backend/01-agent-connections/agent-client`, `02-backend/02-ai-engine`, `02-backend/02-ai-engine/operator` |
| `actions.undo_step` | write | `03-agent/04-action-executor/destructive-actions` | `02-backend/01-agent-connections`, `02-backend/01-agent-connections/agent-client` |
| `alerts.set_status` | write | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/03-user-layer`, `01-frontend/03-user-layer/alert-cards` |
| `audit.query` | read | `03-agent/04-action-executor/audit-log` | `01-frontend/04-action-confirm-ui`, `01-frontend/04-action-confirm-ui/audit-viewer`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `audit.verify` | read | `03-agent/04-action-executor/audit-log` | `01-frontend/04-action-confirm-ui`, `01-frontend/04-action-confirm-ui/audit-viewer` |
| `capture.pause` | write | `03-agent/01-runtime/health-and-metrics` | `01-frontend/01-ui-shell`, `01-frontend/01-ui-shell/status-bar` |
| `capture.resume` | write | `03-agent/01-runtime/health-and-metrics` | `01-frontend/01-ui-shell`, `01-frontend/01-ui-shell/status-bar` |
| `cloud.disable_source` | write | `03-agent/07-collection-modules/cloud-integrations` | `01-frontend/11-settings`, `01-frontend/11-settings/cloud-integrations-settings` |
| `cloud.enable_source` | write | `03-agent/07-collection-modules/cloud-integrations` | `01-frontend/11-settings`, `01-frontend/11-settings/cloud-integrations-settings` |
| `cloud.list_sources` | read | `03-agent/07-collection-modules/cloud-integrations` | `01-frontend/11-settings`, `01-frontend/11-settings/cloud-integrations-settings` |
| `cloud.test_source` | read | `03-agent/07-collection-modules/cloud-integrations` | `01-frontend/11-settings`, `01-frontend/11-settings/cloud-integrations-settings` |
| `compliance.export` | read | `03-agent/06-assessment-modules/compliance-mapping` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/compliance-view` |
| `compliance.list_frameworks` | read | `03-agent/06-assessment-modules/compliance-mapping` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/compliance-view` |
| `compliance.report` | read | `03-agent/06-assessment-modules/compliance-mapping` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/compliance-view` |
| `config.get` | read | `03-agent/01-runtime/config-system` | `01-frontend/11-settings`, `01-frontend/11-settings/route-probing-settings`, `01-frontend/11-settings/storage-and-retention` |
| `config.set` | write | `03-agent/01-runtime/config-system` | `01-frontend/07-canvas-builder`, `01-frontend/07-canvas-builder/drafted-commands`, `01-frontend/11-settings`, `01-frontend/11-settings/route-probing-settings` … |
| `config_check.add_policy` | write | `03-agent/06-assessment-modules/config-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `config_check.explain_check` | read | `03-agent/06-assessment-modules/config-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `config_check.get_results` | read | `03-agent/06-assessment-modules/config-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `config_check.get_score` | read | `03-agent/06-assessment-modules/config-check` | `01-frontend/03-user-layer`, `01-frontend/03-user-layer/onboarding`, `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `config_check.list_policies` | read | `03-agent/06-assessment-modules/config-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `config_check.run_policy` | read | `03-agent/06-assessment-modules/config-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `container_watch.list_containers` | read | `03-agent/07-collection-modules/container-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/containers-view` |
| `container_watch.list_images` | read | `03-agent/07-collection-modules/container-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/containers-view` |
| `container_watch.remove_images` | destructive | `03-agent/07-collection-modules/container-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/containers-view` |
| `cron_watch.get_history` | read | `03-agent/07-collection-modules/cron-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/cron-history-view` |
| `cron_watch.list_entries` | read | `03-agent/07-collection-modules/cron-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/cron-history-view` |
| `dependency_scan.check_package` | read | `03-agent/06-assessment-modules/dependency-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui`, `02-backend/03-coding-runtime`, `02-backend/03-coding-runtime/coding-tools` |
| `dependency_scan.list_findings` | read | `03-agent/06-assessment-modules/dependency-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `dependency_scan.scan_project` | read | `03-agent/06-assessment-modules/dependency-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `destinations.get` | read | `03-agent/03-event-pipeline/known-destinations-cache` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe-panels` |
| `destinations.list` | read | `03-agent/03-event-pipeline/known-destinations-cache` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe`, `01-frontend/09-visual-views/globe-panels` |
| `destinations.set_verdict` | write | `03-agent/03-event-pipeline/known-destinations-cache` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe-panels` |
| `dns_watch.allow_domain` | write | `03-agent/05-detection-modules/dns-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/dns-watch-view` |
| `dns_watch.explain_domain` | read | `03-agent/05-detection-modules/dns-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/dns-watch-view`, `02-backend/02-ai-engine` |
| `dns_watch.list_recent` | read | `03-agent/05-detection-modules/dns-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/dns-watch-view` |
| `file_watch.add_path` | write | `03-agent/05-detection-modules/file-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/file-changes-view` |
| `file_watch.baseline_scan` | read | `03-agent/05-detection-modules/file-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/file-changes-view` |
| `file_watch.get_changes` | read | `03-agent/05-detection-modules/file-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/file-changes-view` |
| `file_watch.get_diff` | read | `03-agent/05-detection-modules/file-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/file-changes-view` |
| `file_watch.list_paths` | read | `03-agent/05-detection-modules/file-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/file-changes-view` |
| `file_watch.remove_path` | write | `03-agent/05-detection-modules/file-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/file-changes-view` |
| `geo.status` | read | `03-agent/03-event-pipeline/enrichment` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe` |
| `health_probes.disk_usage` | read | `03-agent/07-collection-modules/health-probes` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `health_probes.snapshot` | read | `03-agent/07-collection-modules/health-probes` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `kernel_watch.get_watch_set` | read | `03-agent/05-detection-modules/kernel-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/kernel-watch-view` |
| `kernel_watch.list_recent` | read | `03-agent/05-detection-modules/kernel-watch` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/kernel-watch-view` |
| `kill_switch.engage` | write | `03-agent/08-response-modules/kill-switch` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `kill_switch.release` | write | `03-agent/08-response-modules/kill-switch` | `01-frontend/01-ui-shell`, `01-frontend/01-ui-shell/status-bar`, `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `kill_switch.set_allowlist` | write | `03-agent/08-response-modules/kill-switch` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `kill_switch.status` | read | `03-agent/08-response-modules/kill-switch` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `log_stream.add_file` | write | `03-agent/07-collection-modules/log-stream` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/log-sources-view` |
| `log_stream.list_sources` | read | `03-agent/07-collection-modules/log-stream` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/log-sources-view` |
| `log_stream.remove_file` | write | `03-agent/07-collection-modules/log-stream` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/log-sources-view` |
| `log_stream.test_decoder` | read | `03-agent/07-collection-modules/log-stream` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/log-sources-view` |
| `lookups.list` | read | `03-agent/03-event-pipeline/enrichment` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists` |
| `lookups.update` | write | `03-agent/03-event-pipeline/enrichment` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists` |
| `media.access_log` | read | `03-agent/10-media-pipeline/device-access-log` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.camera_status` | read | `03-agent/10-media-pipeline/virtual-camera` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.disable_virtual_camera` | write | `03-agent/10-media-pipeline/virtual-camera` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.disable_virtual_mic` | write | `03-agent/10-media-pipeline/audio-routing` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.enable_virtual_camera` | write | `03-agent/10-media-pipeline/virtual-camera` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.enable_virtual_mic` | write | `03-agent/10-media-pipeline/audio-routing` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.list_audio_devices` | read | `03-agent/10-media-pipeline/audio-routing` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.set_audio_options` | write | `03-agent/10-media-pipeline/audio-routing` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.set_audio_routing` | write | `03-agent/10-media-pipeline/audio-routing` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.set_camera_options` | write | `03-agent/10-media-pipeline/virtual-camera` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `media.set_video_effect` | write | `03-agent/10-media-pipeline/video-effects` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/media-controls-ui` |
| `mitre.lookup` | read | `03-agent/03-event-pipeline/mitre-tagging` | `01-frontend/03-user-layer`, `01-frontend/03-user-layer/details-view`, `02-backend/02-ai-engine`, `02-backend/02-ai-engine/explain-this` |
| `ml.accept_suggestions` | write | `03-agent/11-ml-engine/label-store` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.activate_model` | write | `03-agent/11-ml-engine/model-versions` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.cancel_training` | write | `03-agent/11-ml-engine/model-training` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.dataset_health` | read | `03-agent/11-ml-engine/dataset-gate-and-export` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.delete_model` | destructive | `03-agent/11-ml-engine/model-versions` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.export_dataset` | read | `03-agent/11-ml-engine/dataset-gate-and-export` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.label_stats` | read | `03-agent/11-ml-engine/label-store` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.list_models` | read | `03-agent/11-ml-engine/model-versions` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui`, `01-frontend/09-visual-views`, `01-frontend/09-visual-views/core` |
| `ml.list_suggestions` | read | `03-agent/11-ml-engine/label-store` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.retire_model` | write | `03-agent/11-ml-engine/model-versions` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.score_event` | read | `03-agent/11-ml-engine/anomaly-scoring` | **palette-only** — Debug tool: the anomaly score is already carried on every event and shown in the details view; scoring one event by hand is available from the command palette's generated form. |
| `ml.set_label` | write | `03-agent/11-ml-engine/label-store` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.suggest_labels` | write (suggestions only) | `03-agent/11-ml-engine/label-store` | `02-backend/02-ai-engine`, `02-backend/02-ai-engine/copilot` |
| `ml.train` | write | `03-agent/11-ml-engine/model-training` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `ml.training_status` | read | `03-agent/11-ml-engine/model-training` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/ml-labeling-ui` |
| `network.process_destinations` | read | `03-agent/03-event-pipeline/process-network-rollup` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe-panels` |
| `network.process_rollup` | read | `03-agent/03-event-pipeline/process-network-rollup` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/watched-apps-ui`, `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe-panels` … |
| `pairing.list_clients` | read | `03-agent/12-tool-api/pairing-and-auth` | `01-frontend/02-connections-ui`, `01-frontend/02-connections-ui/paired-devices-ui` |
| `pairing.revoke_client` | write | `03-agent/12-tool-api/pairing-and-auth` | `01-frontend/02-connections-ui`, `01-frontend/02-connections-ui/paired-devices-ui` |
| `privacy.delete_policy` | write | `03-agent/09-traffic-and-privacy/header-policies` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/privacy-policies-ui` |
| `privacy.doh_status` | read | `03-agent/09-traffic-and-privacy/doh-enforcement` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/doh-settings-ui` |
| `privacy.list_policies` | read | `03-agent/09-traffic-and-privacy/header-policies` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/privacy-policies-ui` |
| `privacy.preview_policy` | read | `03-agent/09-traffic-and-privacy/header-policies` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/privacy-policies-ui`, `02-backend/02-ai-engine`, `02-backend/02-ai-engine/copilot` |
| `privacy.save_policy` | write | `03-agent/09-traffic-and-privacy/header-policies` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/privacy-policies-ui` |
| `privacy.set_doh` | write | `03-agent/09-traffic-and-privacy/doh-enforcement` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/doh-settings-ui` |
| `privacy.set_policy_enabled` | write | `03-agent/09-traffic-and-privacy/header-policies` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/privacy-policies-ui` |
| `privacy.set_policy_mode` | write | `03-agent/09-traffic-and-privacy/header-policies` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/privacy-policies-ui` |
| `profiles.delete` | write | `03-agent/04-action-executor/execution-profiles` | `01-frontend/11-settings`, `01-frontend/11-settings/execution-profiles-ui` |
| `profiles.list` | read | `03-agent/04-action-executor/execution-profiles` | `01-frontend/11-settings`, `01-frontend/11-settings/execution-profiles-ui` |
| `profiles.save` | write | `03-agent/04-action-executor/execution-profiles` | `01-frontend/11-settings`, `01-frontend/11-settings/execution-profiles-ui` |
| `profiles.set_active` | write | `03-agent/04-action-executor/execution-profiles` | `01-frontend/11-settings`, `01-frontend/11-settings/execution-profiles-ui` |
| `quarantine.isolate_process` | write | `03-agent/08-response-modules/quarantine` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/services-tree`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` … |
| `quarantine.list` | read | `03-agent/08-response-modules/quarantine` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `quarantine.purge` | destructive | `03-agent/08-response-modules/quarantine` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `quarantine.quarantine_file` | write | `03-agent/08-response-modules/quarantine` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault`, `01-frontend/10-module-detail-views/threat-scan-results` |
| `quarantine.release_process` | write | `03-agent/08-response-modules/quarantine` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `quarantine.restore_file` | write | `03-agent/08-response-modules/quarantine` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.block_domain` | write | `03-agent/08-response-modules/response` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/traffic-inspector-ui`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.block_ip` | write | `03-agent/08-response-modules/response` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe-panels`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` … |
| `response.kill_process` | destructive | `03-agent/08-response-modules/response` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/services-tree`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.list_blocks` | read | `03-agent/08-response-modules/response` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.lock_user` | write | `03-agent/08-response-modules/response` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.remove_file` | write | `03-agent/08-response-modules/response` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.restart_service` | write | `03-agent/08-response-modules/response` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.stop_process` | write | `03-agent/08-response-modules/response` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/services-tree`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.unblock_ip` | write | `03-agent/08-response-modules/response` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `response.unlock_user` | write | `03-agent/08-response-modules/response` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` |
| `routes.get` | read | `03-agent/03-event-pipeline/hop-path-routes` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/globe-panels` |
| `routes.probe_now` | write | `03-agent/03-event-pipeline/hop-path-routes` | `01-frontend/11-settings/route-probing-settings` |
| `routes.status` | read | `03-agent/03-event-pipeline/hop-path-routes` | `01-frontend/11-settings`, `01-frontend/11-settings/route-probing-settings` |
| `rules.delete` | destructive | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui` |
| `rules.get` | read | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui` |
| `rules.list` | read | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui` |
| `rules.save` | write | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui` |
| `rules.set_enabled` | write | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui` |
| `rules.test` | read | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui` |
| `rules.validate` | read | `03-agent/03-event-pipeline/rules-engine` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/rules-ui`, `02-backend/02-ai-engine`, `02-backend/02-ai-engine/copilot` |
| `secret_scan.fix_permissions` | write | `03-agent/06-assessment-modules/secret-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `secret_scan.install_git_hook` | write | `03-agent/06-assessment-modules/secret-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `secret_scan.list_findings` | read | `03-agent/06-assessment-modules/secret-scan` | `01-frontend/03-user-layer`, `01-frontend/03-user-layer/onboarding`, `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `secret_scan.scan_path` | read | `03-agent/06-assessment-modules/secret-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui`, `02-backend/03-coding-runtime`, `02-backend/03-coding-runtime/git-integration` |
| `secret_scan.scan_repo` | read | `03-agent/06-assessment-modules/secret-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `secret_scan.suppress` | write | `03-agent/06-assessment-modules/secret-scan` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `storage.stats` | read | `03-agent/01-runtime/encrypted-storage` | `01-frontend/01-ui-shell`, `01-frontend/01-ui-shell/agent-health-strip`, `01-frontend/11-settings`, `01-frontend/11-settings/storage-and-retention` |
| `system.modules` | read | `03-agent/01-runtime/module-loader` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `system.set_module_enabled` | write | `03-agent/01-runtime/module-loader` | `01-frontend/07-canvas-builder`, `01-frontend/07-canvas-builder/drafted-commands`, `01-frontend/08-feature-views`, `01-frontend/08-feature-views/compliance-view` … |
| `system.status` | read | `03-agent/01-runtime/health-and-metrics` | `01-frontend/01-ui-shell`, `01-frontend/01-ui-shell/agent-health-strip`, `01-frontend/01-ui-shell/status-bar`, `01-frontend/03-user-layer` … |
| `system_map.get_diff` | read | `03-agent/06-assessment-modules/system-map` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/system-inventory-view` |
| `system_map.get_inventory` | read | `03-agent/06-assessment-modules/system-map` | `01-frontend/07-canvas-builder`, `01-frontend/07-canvas-builder/node-graph`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/system-inventory-view` |
| `system_map.get_process_tree` | read | `03-agent/06-assessment-modules/system-map` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/services-tree` |
| `system_map.list_packages` | read | `03-agent/06-assessment-modules/system-map` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/system-inventory-view` |
| `system_map.list_ports` | read | `03-agent/06-assessment-modules/system-map` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/system-inventory-view` |
| `system_map.owning_package` | read | `03-agent/06-assessment-modules/system-map` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/system-inventory-view` |
| `threat_intel.import_list` | write | `03-agent/05-detection-modules/threat-intel` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists` |
| `threat_intel.list_feeds` | read | `03-agent/05-detection-modules/threat-intel` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists` |
| `threat_intel.lookup` | read | `03-agent/05-detection-modules/threat-intel` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists`, `02-backend/02-ai-engine` |
| `threat_intel.remove_list` | write | `03-agent/05-detection-modules/threat-intel` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists` |
| `threat_intel.update_feeds` | write | `03-agent/05-detection-modules/threat-intel` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-intel-lists` |
| `threat_scan.add_yara_rules` | write | `03-agent/05-detection-modules/threat-scan` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-scan-results` |
| `threat_scan.list_engines` | read | `03-agent/05-detection-modules/threat-scan` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-scan-results` |
| `threat_scan.run_rootkit_check` | read | `03-agent/05-detection-modules/threat-scan` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-scan-results` |
| `threat_scan.scan_path` | read | `03-agent/05-detection-modules/threat-scan` | `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-scan-results` |
| `threat_scan.scan_process` | read | `03-agent/05-detection-modules/threat-scan` | `01-frontend/09-visual-views`, `01-frontend/09-visual-views/services-tree`, `01-frontend/10-module-detail-views`, `01-frontend/10-module-detail-views/threat-scan-results` |
| `traffic.bypass_domain` | write | `03-agent/09-traffic-and-privacy/tls-interception` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/deep-inspection-consent` |
| `traffic.ca_status` | read | `03-agent/09-traffic-and-privacy/tls-interception` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/deep-inspection-consent` |
| `traffic.disable_app` | write | `03-agent/09-traffic-and-privacy/local-proxy` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/watched-apps-ui` |
| `traffic.disable_interception` | write | `03-agent/09-traffic-and-privacy/tls-interception` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/deep-inspection-consent` |
| `traffic.enable_app` | write | `03-agent/09-traffic-and-privacy/local-proxy` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/watched-apps-ui` |
| `traffic.enable_interception` | write | `03-agent/09-traffic-and-privacy/tls-interception` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/deep-inspection-consent`, `01-frontend/08-feature-views/privacy-policies-ui` |
| `traffic.get_request` | read | `03-agent/09-traffic-and-privacy/traffic-inspection` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/traffic-inspector-ui` |
| `traffic.list_apps` | read | `03-agent/09-traffic-and-privacy/local-proxy` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/watched-apps-ui` |
| `traffic.list_requests` | read | `03-agent/09-traffic-and-privacy/traffic-inspection` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/traffic-inspector-ui` |
| `usb_guard.allow_device` | write | `03-agent/08-response-modules/usb-guard` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `usb_guard.deny_device` | write | `03-agent/08-response-modules/usb-guard` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `usb_guard.list_devices` | read | `03-agent/08-response-modules/usb-guard` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `usb_guard.list_rules` | read | `03-agent/08-response-modules/usb-guard` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `usb_guard.set_mode` | write | `03-agent/08-response-modules/usb-guard` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `vuln_check.import_db` | write | `03-agent/06-assessment-modules/vuln-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `vuln_check.list_findings` | read | `03-agent/06-assessment-modules/vuln-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `vuln_check.status` | read | `03-agent/06-assessment-modules/vuln-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |
| `vuln_check.summary` | read | `03-agent/06-assessment-modules/vuln-check` | `01-frontend/08-feature-views`, `01-frontend/08-feature-views/modules-ui` |

## 6. Build status by increment (D-063 to D-065)

Where every spec's behaviors are built: `inc-0`, `inc-1` and `inc-2` make up v1; `queue #n` is a group in `20-increments/RETURN-QUEUE.md`. Behavior numbers are in brackets when a spec is split. Source of truth: `20-increments/`.

| Spec | Behaviors | Built in |
|---|--:|---|
| `01-frontend/01-ui-shell/agent-health-strip` | 7 | queue #2 |
| `01-frontend/01-ui-shell/command-palette` | 7 | queue #4 |
| `01-frontend/01-ui-shell/design-system-components` | 6 | inc-0 [2–4, 6] · inc-1 [1, 5] |
| `01-frontend/01-ui-shell/navigation-and-tabs` | 6 | inc-0 [1, 6] · inc-1 [2, 4–5] · queue #13 [3] |
| `01-frontend/01-ui-shell/status-bar` | 8 | inc-0 [1–2, 7] · inc-1 [3, 5–6] · queue #1 [4] · queue #8 [8] |
| `01-frontend/01-ui-shell/ui-state-architecture` | 5 | inc-0 |
| `01-frontend/01-ui-shell/window-and-titlebar` | 6 | inc-0 [1–4, 6] · inc-1 [5] |
| `01-frontend/02-connections-ui/connection-health` | 5 | inc-2 |
| `01-frontend/02-connections-ui/paired-devices-ui` | 6 | inc-2 |
| `01-frontend/02-connections-ui/project-switcher` | 5 | inc-2 |
| `01-frontend/03-user-layer/alert-cards` | 7 | inc-1 [1–2, 4, 6–7] · inc-2 [3, 5] |
| `01-frontend/03-user-layer/details-view` | 6 | inc-1 |
| `01-frontend/03-user-layer/event-stream-view` | 6 | inc-0 [1–2, 4–5] · inc-1 [3, 6] |
| `01-frontend/03-user-layer/onboarding` | 6 | inc-1 [1–3, 5–6] · queue #3 [4] |
| `01-frontend/03-user-layer/plain-summaries` | 5 | inc-1 |
| `01-frontend/03-user-layer/risk-levels` | 4 | inc-1 |
| `01-frontend/04-action-confirm-ui/audit-viewer` | 5 | inc-2 |
| `01-frontend/04-action-confirm-ui/confirm-dialogs` | 6 | inc-2 |
| `01-frontend/04-action-confirm-ui/plan-view` | 8 | inc-2 |
| `01-frontend/05-ai-ui/ai-activity-view` | 3 | queue #4 |
| `01-frontend/05-ai-ui/assistant-panel` | 10 | inc-1 [1–4, 6–10] · inc-2 [5] |
| `01-frontend/05-ai-ui/model-settings-ui` | 4 | inc-1 |
| `01-frontend/06-terminal-and-coding-ui/diff-and-checkpoints` | 5 | queue #4 |
| `01-frontend/06-terminal-and-coding-ui/natural-language-routing` | 5 | queue #4 |
| `01-frontend/06-terminal-and-coding-ui/saved-commands-and-notebooks` | 7 | queue #4 |
| `01-frontend/06-terminal-and-coding-ui/terminal-blocks` | 7 | queue #4 |
| `01-frontend/07-canvas-builder/component-palette` | 4 | queue #13 |
| `01-frontend/07-canvas-builder/drafted-commands` | 4 | queue #13 |
| `01-frontend/07-canvas-builder/node-detail-modal` | 4 | queue #13 |
| `01-frontend/07-canvas-builder/node-graph` | 6 | queue #13 |
| `01-frontend/07-canvas-builder/node-linking` | 4 | queue #13 |
| `01-frontend/08-feature-views/compliance-view` | 6 | queue #7 |
| `01-frontend/08-feature-views/deep-inspection-consent` | 6 | queue #8 |
| `01-frontend/08-feature-views/doh-settings-ui` | 6 | queue #8 |
| `01-frontend/08-feature-views/media-controls-ui` | 6 | queue #14 |
| `01-frontend/08-feature-views/ml-labeling-ui` | 9 | queue #12 |
| `01-frontend/08-feature-views/modules-ui` | 7 | queue #7 |
| `01-frontend/08-feature-views/privacy-policies-ui` | 7 | queue #8 |
| `01-frontend/08-feature-views/rules-ui` | 6 | queue #7 |
| `01-frontend/08-feature-views/traffic-inspector-ui` | 5 | queue #8 |
| `01-frontend/08-feature-views/watched-apps-ui` | 7 | queue #8 |
| `01-frontend/09-visual-views/core` | 4 | queue #13 |
| `01-frontend/09-visual-views/globe` | 10 | inc-1 |
| `01-frontend/09-visual-views/globe-panels` | 7 | inc-1 [1–4] · inc-2 [5] · queue #9 [6–7] |
| `01-frontend/09-visual-views/river` | 5 | queue #13 |
| `01-frontend/09-visual-views/services-tree` | 7 | inc-1 [1, 5–6] · queue #2 [2–3, 7] · queue #12 [4] |
| `01-frontend/10-module-detail-views/blocks-and-quarantine-vault` | 6 | queue #2 |
| `01-frontend/10-module-detail-views/containers-view` | 5 | queue #6 |
| `01-frontend/10-module-detail-views/cron-history-view` | 5 | queue #3 |
| `01-frontend/10-module-detail-views/dns-watch-view` | 5 | queue #5 |
| `01-frontend/10-module-detail-views/file-changes-view` | 5 | queue #2 |
| `01-frontend/10-module-detail-views/kernel-watch-view` | 5 | queue #2 |
| `01-frontend/10-module-detail-views/log-sources-view` | 5 | queue #1 |
| `01-frontend/10-module-detail-views/system-inventory-view` | 5 | queue #7 |
| `01-frontend/10-module-detail-views/threat-intel-lists` | 6 | queue #5 |
| `01-frontend/10-module-detail-views/threat-scan-results` | 6 | queue #2 |
| `01-frontend/11-settings/cloud-integrations-settings` | 5 | queue #11 |
| `01-frontend/11-settings/execution-profiles-ui` | 5 | queue #7 |
| `01-frontend/11-settings/route-probing-settings` | 5 | queue #9 |
| `01-frontend/11-settings/storage-and-retention` | 5 | queue #7 |
| `02-backend/01-agent-connections/agent-client` | 7 | inc-0 [1–2, 4–5] · inc-1 [6–7] · inc-2 [3] |
| `02-backend/01-agent-connections/agent-discovery-and-pairing` | 6 | inc-2 |
| `02-backend/02-ai-engine/ai-runtime` | 7 | inc-1 |
| `02-backend/02-ai-engine/copilot` | 6 | inc-1 [6] · inc-2 [5] · queue #4 [1–4] |
| `02-backend/02-ai-engine/explain-this` | 4 | inc-1 |
| `02-backend/02-ai-engine/llm-providers` | 5 | inc-1 |
| `02-backend/02-ai-engine/model-adapter` | 10 | inc-1 |
| `02-backend/02-ai-engine/model-router` | 4 | inc-1 |
| `02-backend/02-ai-engine/multi-model` | 4 | queue #4 |
| `02-backend/02-ai-engine/operator` | 6 | queue #4 |
| `02-backend/02-ai-engine/privacy-guard` | 5 | inc-1 |
| `02-backend/02-ai-engine/prompt-injection-defense` | 4 | inc-1 |
| `02-backend/03-coding-runtime/coding-tools` | 6 | queue #4 |
| `02-backend/03-coding-runtime/git-integration` | 5 | queue #4 |
| `02-backend/03-coding-runtime/sandbox` | 5 | queue #4 |
| `02-backend/03-coding-runtime/workspace` | 5 | queue #4 |
| `02-backend/04-local-app-data/saved-commands-store` | 6 | queue #4 |
| `02-backend/04-local-app-data/ui-cache-and-checkpoints` | 6 | queue #4 |
| `03-agent/01-runtime/config-system` | 7 | inc-0 [1, 3] · inc-1 [2, 4–7] |
| `03-agent/01-runtime/encrypted-storage` | 8 | inc-0 [1–4, 8] · inc-1 [5–7] |
| `03-agent/01-runtime/health-and-metrics` | 5 | inc-0 [1] · inc-1 [2–5] |
| `03-agent/01-runtime/module-loader` | 9 | inc-2 |
| `03-agent/01-runtime/process-and-privileges` | 8 | inc-0 [1–2, 4–5, 7–8] · inc-1 [3, 6] |
| `03-agent/01-runtime/self-protection` | 6 | queue #2 |
| `03-agent/02-capture-core/device-events` | 6 | queue #10 |
| `03-agent/02-capture-core/ebpf-dns` | 5 | inc-1 |
| `03-agent/02-capture-core/ebpf-file` | 6 | queue #2 |
| `03-agent/02-capture-core/ebpf-network` | 7 | inc-1 |
| `03-agent/02-capture-core/ebpf-process` | 8 | inc-0 [1–5, 8] · inc-1 [6–7] |
| `03-agent/02-capture-core/ebpf-syscall` | 5 | queue #2 |
| `03-agent/02-capture-core/performance-budget` | 6 | inc-1 |
| `03-agent/02-capture-core/redaction` | 7 | inc-0 [2–4, 6–7] · inc-1 [1, 5] |
| `03-agent/03-event-pipeline/enrichment` | 7 | inc-1 |
| `03-agent/03-event-pipeline/event-queue` | 6 | inc-0 [1–4] · inc-1 [5–6] |
| `03-agent/03-event-pipeline/hop-path-routes` | 7 | queue #9 |
| `03-agent/03-event-pipeline/known-destinations-cache` | 10 | inc-1 |
| `03-agent/03-event-pipeline/mitre-tagging` | 4 | queue #2 |
| `03-agent/03-event-pipeline/normalization` | 7 | inc-0 [1–3, 6–7] · inc-1 [4–5] |
| `03-agent/03-event-pipeline/process-network-rollup` | 7 | inc-1 |
| `03-agent/03-event-pipeline/rules-engine` | 10 | inc-1 [1–5, 7, 9–10] · queue #12 [6, 8] |
| `03-agent/04-action-executor/audit-log` | 6 | inc-2 |
| `03-agent/04-action-executor/destructive-actions` | 5 | inc-2 |
| `03-agent/04-action-executor/dry-run` | 4 | inc-2 |
| `03-agent/04-action-executor/execution-profiles` | 6 | inc-2 |
| `03-agent/04-action-executor/plan-confirm-execute` | 10 | inc-2 |
| `03-agent/05-detection-modules/dns-watch` | 7 | queue #5 |
| `03-agent/05-detection-modules/file-watch` | 9 | queue #2 |
| `03-agent/05-detection-modules/kernel-watch` | 9 | queue #2 |
| `03-agent/05-detection-modules/threat-intel` | 7 | queue #5 |
| `03-agent/05-detection-modules/threat-scan` | 7 | queue #2 |
| `03-agent/06-assessment-modules/compliance-mapping` | 6 | queue #7 |
| `03-agent/06-assessment-modules/config-check` | 7 | queue #7 |
| `03-agent/06-assessment-modules/dependency-scan` | 6 | queue #3 |
| `03-agent/06-assessment-modules/secret-scan` | 8 | queue #3 |
| `03-agent/06-assessment-modules/system-map` | 6 | queue #7 |
| `03-agent/06-assessment-modules/vuln-check` | 7 | queue #7 |
| `03-agent/07-collection-modules/cloud-integrations` | 7 | queue #11 |
| `03-agent/07-collection-modules/container-watch` | 7 | queue #6 |
| `03-agent/07-collection-modules/cron-watch` | 5 | queue #3 |
| `03-agent/07-collection-modules/health-probes` | 4 | queue #6 |
| `03-agent/07-collection-modules/log-stream` | 7 | queue #1 |
| `03-agent/08-response-modules/kill-switch` | 8 | queue #1 |
| `03-agent/08-response-modules/quarantine` | 7 | queue #2 |
| `03-agent/08-response-modules/response` | 8 | inc-2 |
| `03-agent/08-response-modules/usb-guard` | 7 | queue #10 |
| `03-agent/09-traffic-and-privacy/doh-enforcement` | 5 | queue #8 |
| `03-agent/09-traffic-and-privacy/header-policies` | 7 | queue #8 |
| `03-agent/09-traffic-and-privacy/local-proxy` | 6 | queue #8 |
| `03-agent/09-traffic-and-privacy/tls-interception` | 7 | queue #8 |
| `03-agent/09-traffic-and-privacy/traffic-inspection` | 5 | queue #8 |
| `03-agent/10-media-pipeline/audio-routing` | 5 | queue #14 |
| `03-agent/10-media-pipeline/device-access-log` | 4 | queue #14 |
| `03-agent/10-media-pipeline/video-effects` | 6 | queue #14 |
| `03-agent/10-media-pipeline/virtual-camera` | 6 | queue #14 |
| `03-agent/11-ml-engine/anomaly-scoring` | 5 | queue #12 |
| `03-agent/11-ml-engine/dataset-gate-and-export` | 5 | queue #12 |
| `03-agent/11-ml-engine/label-store` | 6 | queue #12 |
| `03-agent/11-ml-engine/model-training` | 6 | queue #12 |
| `03-agent/11-ml-engine/model-versions` | 5 | queue #12 |
| `03-agent/12-tool-api/event-subscriptions` | 6 | inc-0 [1–3, 6] · inc-1 [4–5] |
| `03-agent/12-tool-api/local-socket-server` | 7 | inc-0 [1–5, 7] · inc-1 [6] |
| `03-agent/12-tool-api/mcp-bridge` | 5 | queue #4 |
| `03-agent/12-tool-api/pairing-and-auth` | 6 | inc-2 |
| `03-agent/12-tool-api/remote-server` | 8 | inc-2 |
| `03-agent/12-tool-api/tool-registry` | 5 | inc-0 [1–3, 5] · inc-1 [4] |
| `03-agent/13-cli-and-packaging/cli-output-design` | 8 | inc-1 |
| `03-agent/13-cli-and-packaging/commands` | 9 | inc-0 [1–2, 8–9] · inc-1 [3] · inc-2 [6] · queue #1 [7] · queue #3 [4] · queue #6 [5] |
| `03-agent/13-cli-and-packaging/headless-confirmations` | 5 | inc-2 |
| `03-agent/13-cli-and-packaging/install-and-service` | 5 | inc-0 [1–3, 5] · inc-1 [4] |
| `99-integration/agent-app-wiring` | 6 | inc-1 |
| `99-integration/end-to-end-tests` | 9 | inc-1 [2–3, 6] · inc-2 [4, 7, 9] · queue #1 [5] · queue #8 [8] · queue #12 [1] |
| `99-integration/multi-agent-tests` | 6 | inc-2 [1–5] · queue #4 [6] |
| `99-integration/packaging` | 6 | inc-1 |
| `99-integration/release-checklist` | 6 | inc-1 |
