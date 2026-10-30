"""ARCHIVE — used once in Pass A (2026-10-01) to write 20-increments/.
The INCREMENT.md and RETURN-QUEUE.md files are now the source of truth and are edited by hand
(prompts/planning/pull-next-increment.md). Re-running this would overwrite those edits. Kept for the record."""
# Single source for Pass A increment/queue tables. Behaviors: "all" or list of ints.
FE, BE, AG, IN = "01-frontend", "02-backend", "03-agent", "99-integration"
INC0 = {
 "frontend": [
  (f"{FE}/01-ui-shell/ui-state-architecture", "all", "store and slices the later screens plug into"),
  (f"{FE}/01-ui-shell/design-system-components", [2,3,4,6], "only the components these screens use; tokens, focus, labels, motion"),
  (f"{FE}/01-ui-shell/window-and-titlebar", [1,2,3,4,6], "frameless window, drag, buttons, resize"),
  (f"{FE}/01-ui-shell/navigation-and-tabs", [1,6], "one main tab; unknown view never crashes"),
  (f"{FE}/01-ui-shell/status-bar", [1,2,7], "CAPTURING/PAUSED/OFFLINE pill and latency"),
  (f"{FE}/03-user-layer/event-stream-view", [1,2,4,5], "live process events; pause; dropped counts"),
 ],
 "backend": [
  (f"{BE}/01-agent-connections/agent-client", [1,2,4,5], "local socket only: hello, calls, subscriptions, timeouts"),
 ],
 "agent": [
  (f"{AG}/01-runtime/process-and-privileges", [1,2,4,5,7,8], "lock, kernel check, startup order, shutdown, systemd ready"),
  (f"{AG}/01-runtime/config-system", [1,3], "defaults and file read"),
  (f"{AG}/01-runtime/encrypted-storage", [1,2,3,4,8], "key, encryption, migrations, crash safety"),
  (f"{AG}/01-runtime/health-and-metrics", [1], "`system.status` for the pill and `symbiot status`"),
  (f"{AG}/02-capture-core/redaction", [2,3,4,6,7], "secrets in command lines (P6 is a hard line, so it starts here)"),
  (f"{AG}/02-capture-core/ebpf-process", [1,2,3,4,5,8], "exec/exit, lineage, args through the redactor"),
  (f"{AG}/03-event-pipeline/event-queue", [1,2,3,4], "non-blocking queue with priorities"),
  (f"{AG}/03-event-pipeline/normalization", [1,2,3,6,7], "ids, sequence, batched storage, live publish"),
  (f"{AG}/12-tool-api/local-socket-server", [1,2,3,4,5,7], "group-only socket, hello, limits"),
  (f"{AG}/12-tool-api/tool-registry", [1,2,3,5], "list and validate tools"),
  (f"{AG}/12-tool-api/event-subscriptions", [1,2,3,6], "live push with batching"),
  (f"{AG}/13-cli-and-packaging/install-and-service", [1,2,3,5], ".deb, preflight, hardened unit, `symbiot doctor`"),
  (f"{AG}/13-cli-and-packaging/commands", [1,2,8,9], "`symbiot status`, `events tail`, `--json`, plain fixes"),
 ],
}
INC1_ALL = {
 "frontend": [
  (f"{FE}/01-ui-shell/design-system-components", [1,5], "the full component set and visual tests"),
  (f"{FE}/01-ui-shell/window-and-titlebar", [5], "close to tray"),
  (f"{FE}/01-ui-shell/navigation-and-tabs", [2,4,5], "shortcuts, jump menu, history"),
  (f"{FE}/01-ui-shell/status-bar", [3,5,6], "NOTHING LEAVES badge, paused banner, theme and Pro"),
  (f"{FE}/02-connections-ui/connection-health", "all", ""),
  (f"{FE}/02-connections-ui/project-switcher", "all", "laptop + server"),
  (f"{FE}/02-connections-ui/paired-devices-ui", "all", "see and revoke paired Apps"),
  (f"{FE}/03-user-layer/event-stream-view", [3,6], "filters, open details"),
  (f"{FE}/03-user-layer/alert-cards", "all", ""),
  (f"{FE}/03-user-layer/details-view", "all", ""),
  (f"{FE}/03-user-layer/plain-summaries", "all", ""),
  (f"{FE}/03-user-layer/risk-levels", "all", ""),
  (f"{FE}/03-user-layer/onboarding", [1,2,3,5,6], "step 4 checks wait for the scanners"),
  (f"{FE}/04-action-confirm-ui/plan-view", "all", ""),
  (f"{FE}/04-action-confirm-ui/confirm-dialogs", "all", ""),
  (f"{FE}/04-action-confirm-ui/audit-viewer", "all", ""),
  (f"{FE}/05-ai-ui/model-settings-ui", "all", "local vs cloud, test task T5"),
  (f"{FE}/09-visual-views/globe", "all", ""),
  (f"{FE}/09-visual-views/globe-panels", [1,2,3,4,5], "hop path (6, 7) waits for D-045 and spike S11"),
  (f"{FE}/09-visual-views/services-tree", [1,5,6], "malware, quarantine and scan actions wait for their modules"),
 ],
 "backend": [
  (f"{BE}/01-agent-connections/agent-client", [3,6,7], "confirm as human, reconnect, key isolation"),
  (f"{BE}/01-agent-connections/agent-discovery-and-pairing", "all", ""),
  (f"{BE}/02-ai-engine/ai-runtime", "all", ""),
  (f"{BE}/02-ai-engine/llm-providers", "all", ""),
  (f"{BE}/02-ai-engine/model-router", "all", ""),
  (f"{BE}/02-ai-engine/explain-this", "all", ""),
  (f"{BE}/02-ai-engine/privacy-guard", "all", "P1 and P6 for any cloud model"),
  (f"{BE}/02-ai-engine/prompt-injection-defense", "all", "P5 is a hard line"),
 ],
 "agent": [
  (f"{AG}/01-runtime/process-and-privileges", [3,6], "capability drop, reload"),
  (f"{AG}/01-runtime/config-system", [2,4,5,6,7], ""),
  (f"{AG}/01-runtime/encrypted-storage", [5,6,7], ""),
  (f"{AG}/01-runtime/health-and-metrics", [2,3,4,5], ""),
  (f"{AG}/01-runtime/module-loader", "all", "response is a module"),
  (f"{AG}/02-capture-core/redaction", [1,5], "headers, custom rules"),
  (f"{AG}/02-capture-core/ebpf-process", [6,7], "hashes, container ids"),
  (f"{AG}/02-capture-core/ebpf-network", "all", ""),
  (f"{AG}/02-capture-core/ebpf-dns", "all", ""),
  (f"{AG}/02-capture-core/performance-budget", "all", ""),
  (f"{AG}/03-event-pipeline/event-queue", [5,6], ""),
  (f"{AG}/03-event-pipeline/normalization", [4,5], ""),
  (f"{AG}/03-event-pipeline/enrichment", "all", ""),
  (f"{AG}/03-event-pipeline/known-destinations-cache", "all", ""),
  (f"{AG}/03-event-pipeline/process-network-rollup", "all", ""),
  (f"{AG}/03-event-pipeline/rules-engine", [1,2,3,4,5,7,9,10], "ML and label rules (6, 8) wait for the ML engine"),
  (f"{AG}/04-action-executor/plan-confirm-execute", "all", ""),
  (f"{AG}/04-action-executor/execution-profiles", "all", "built-in profiles; the editor screen waits"),
  (f"{AG}/04-action-executor/destructive-actions", "all", ""),
  (f"{AG}/04-action-executor/dry-run", "all", ""),
  (f"{AG}/04-action-executor/audit-log", "all", ""),
  (f"{AG}/08-response-modules/response", "all", "block, stop, undo"),
  (f"{AG}/12-tool-api/local-socket-server", [6], ""),
  (f"{AG}/12-tool-api/tool-registry", [4], ""),
  (f"{AG}/12-tool-api/event-subscriptions", [4,5], ""),
  (f"{AG}/12-tool-api/pairing-and-auth", "all", "laptop ↔ server"),
  (f"{AG}/12-tool-api/remote-server", "all", ""),
  (f"{AG}/13-cli-and-packaging/install-and-service", [4], "clean uninstall"),
  (f"{AG}/13-cli-and-packaging/commands", [3,6], "alerts, tools"),
  (f"{AG}/13-cli-and-packaging/cli-output-design", "all", ""),
  (f"{AG}/13-cli-and-packaging/headless-confirmations", "all", "confirm plans on the server"),
 ],
 "integration": [
  (f"{IN}/agent-app-wiring", "all", "registries cover the modules of this increment; reworded at Pass C"),
  (f"{IN}/end-to-end-tests", [2,3,4,6,7,9], ""),
  (f"{IN}/multi-agent-tests", [1,2,3,4,5], ""),
  (f"{IN}/packaging", "all", "distro list trimmed at Pass C if needed"),
  (f"{IN}/release-checklist", "all", ""),
 ],
}
# Return queue: rank, name, trigger, [(spec, behaviors)]
Q = [
 (1, "Server attacks and emergency stop", "≥ 3 charter users run internet-facing servers and ask about logins, attacks or cutting the network", [
   (f"{AG}/07-collection-modules/log-stream","all"), (f"{FE}/10-module-detail-views/log-sources-view","all"),
   (f"{AG}/08-response-modules/kill-switch","all"),
   (f"{FE}/01-ui-shell/status-bar",[4]), (f"{AG}/13-cli-and-packaging/commands",[7]), (f"{IN}/end-to-end-tests",[5])]),
 (2, "Malware and what changed", "H1 stories involve something changed, installed or hidden on a machine", [
   (f"{AG}/02-capture-core/ebpf-file","all"), (f"{AG}/02-capture-core/ebpf-syscall","all"),
   (f"{AG}/05-detection-modules/file-watch","all"), (f"{AG}/05-detection-modules/threat-scan","all"), (f"{AG}/05-detection-modules/kernel-watch","all"),
   (f"{AG}/08-response-modules/quarantine","all"), (f"{AG}/01-runtime/self-protection","all"), (f"{AG}/03-event-pipeline/mitre-tagging","all"),
   (f"{FE}/01-ui-shell/agent-health-strip","all"), (f"{FE}/10-module-detail-views/file-changes-view","all"),
   (f"{FE}/10-module-detail-views/threat-scan-results","all"), (f"{FE}/10-module-detail-views/kernel-watch-view","all"),
   (f"{FE}/10-module-detail-views/blocks-and-quarantine-vault","all"), (f"{FE}/09-visual-views/services-tree",[2,3,7])]),
 (3, "Developer protections", "leaked-key or supply-chain stories in interviews", [
   (f"{AG}/06-assessment-modules/secret-scan","all"), (f"{AG}/06-assessment-modules/dependency-scan","all"),
   (f"{AG}/07-collection-modules/cron-watch","all"), (f"{FE}/10-module-detail-views/cron-history-view","all"),
   (f"{FE}/03-user-layer/onboarding",[4]), (f"{AG}/13-cli-and-packaging/commands",[4])]),
 (4, "AI agent watcher and coding agent", "H3 passes (moves to rank 1 if it is the strongest pain)", [
   (f"{BE}/03-coding-runtime/coding-tools","all"), (f"{BE}/03-coding-runtime/git-integration","all"),
   (f"{BE}/03-coding-runtime/sandbox","all"), (f"{BE}/03-coding-runtime/workspace","all"),
   (f"{FE}/06-terminal-and-coding-ui/terminal-blocks","all"), (f"{FE}/06-terminal-and-coding-ui/diff-and-checkpoints","all"),
   (f"{FE}/06-terminal-and-coding-ui/natural-language-routing","all"), (f"{FE}/06-terminal-and-coding-ui/saved-commands-and-notebooks","all"),
   (f"{BE}/02-ai-engine/copilot","all"), (f"{BE}/02-ai-engine/operator","all"), (f"{BE}/02-ai-engine/multi-model","all"),
   (f"{FE}/05-ai-ui/ai-activity-view","all"), (f"{FE}/01-ui-shell/command-palette","all"),
   (f"{BE}/04-local-app-data/saved-commands-store","all"), (f"{BE}/04-local-app-data/ui-cache-and-checkpoints","all"),
   (f"{AG}/12-tool-api/mcp-bridge","all"), (f"{IN}/multi-agent-tests",[6])]),
 (5, "DNS and threat intelligence", "users ask whether a domain or address is known to be bad", [
   (f"{AG}/05-detection-modules/dns-watch","all"), (f"{AG}/05-detection-modules/threat-intel","all"),
   (f"{FE}/10-module-detail-views/dns-watch-view","all"), (f"{FE}/10-module-detail-views/threat-intel-lists","all")]),
 (6, "Containers and services", "≥ 3 users run Docker or long-running services on the watched servers", [
   (f"{AG}/07-collection-modules/container-watch","all"), (f"{AG}/07-collection-modules/health-probes","all"),
   (f"{FE}/10-module-detail-views/containers-view","all"), (f"{AG}/13-cli-and-packaging/commands",[5])]),
 (7, "Team buyer needs", "H9 passes and team leads name these as must-haves", [
   (f"{AG}/06-assessment-modules/vuln-check","all"), (f"{AG}/06-assessment-modules/config-check","all"),
   (f"{AG}/06-assessment-modules/compliance-mapping","all"), (f"{AG}/06-assessment-modules/system-map","all"),
   (f"{FE}/08-feature-views/compliance-view","all"), (f"{FE}/08-feature-views/modules-ui","all"),
   (f"{FE}/08-feature-views/rules-ui","all"), (f"{FE}/10-module-detail-views/system-inventory-view","all"),
   (f"{FE}/11-settings/execution-profiles-ui","all"), (f"{FE}/11-settings/storage-and-retention","all")]),
 (8, "Deep inspection and privacy", "spike S7 passes and users ask what is inside the traffic", [
   (f"{AG}/09-traffic-and-privacy/local-proxy","all"), (f"{AG}/09-traffic-and-privacy/tls-interception","all"),
   (f"{AG}/09-traffic-and-privacy/traffic-inspection","all"), (f"{AG}/09-traffic-and-privacy/header-policies","all"),
   (f"{AG}/09-traffic-and-privacy/doh-enforcement","all"),
   (f"{FE}/08-feature-views/deep-inspection-consent","all"), (f"{FE}/08-feature-views/traffic-inspector-ui","all"),
   (f"{FE}/08-feature-views/privacy-policies-ui","all"), (f"{FE}/08-feature-views/doh-settings-ui","all"),
   (f"{FE}/08-feature-views/watched-apps-ui","all"), (f"{FE}/01-ui-shell/status-bar",[8]), (f"{IN}/end-to-end-tests",[8])]),
 (9, "Hop path", "D-045 accepted, spike S11 passes and users find routes useful in prototype tests", [
   (f"{AG}/03-event-pipeline/hop-path-routes","all"), (f"{FE}/11-settings/route-probing-settings","all"),
   (f"{FE}/09-visual-views/globe-panels",[6,7])]),
 (10, "Devices", "laptop users ask for USB control", [
   (f"{AG}/08-response-modules/usb-guard","all"), (f"{AG}/02-capture-core/device-events","all")]),
 (11, "Cloud sources", "team leads ask for cloud audit in the same place", [
   (f"{AG}/07-collection-modules/cloud-integrations","all"), (f"{FE}/11-settings/cloud-integrations-settings","all")]),
 (12, "ML engine", "rules alone measurably produce too much noise or miss real events", [
   (f"{AG}/11-ml-engine/anomaly-scoring","all"), (f"{AG}/11-ml-engine/dataset-gate-and-export","all"),
   (f"{AG}/11-ml-engine/label-store","all"), (f"{AG}/11-ml-engine/model-training","all"), (f"{AG}/11-ml-engine/model-versions","all"),
   (f"{FE}/08-feature-views/ml-labeling-ui","all"), (f"{AG}/03-event-pipeline/rules-engine",[6,8]),
   (f"{FE}/09-visual-views/services-tree",[4]), (f"{IN}/end-to-end-tests",[1])]),
 (13, "Canvas and extra views", "users ask to see or automate their own flows", [
   (f"{FE}/07-canvas-builder/component-palette","all"), (f"{FE}/07-canvas-builder/drafted-commands","all"),
   (f"{FE}/07-canvas-builder/node-detail-modal","all"), (f"{FE}/07-canvas-builder/node-graph","all"),
   (f"{FE}/07-canvas-builder/node-linking","all"), (f"{FE}/09-visual-views/core","all"), (f"{FE}/09-visual-views/river","all"),
   (f"{FE}/01-ui-shell/navigation-and-tabs",[3])]),
 (14, "Media pipeline", "last; only on clear, repeated demand", [
   (f"{AG}/10-media-pipeline/audio-routing","all"), (f"{AG}/10-media-pipeline/device-access-log","all"),
   (f"{AG}/10-media-pipeline/video-effects","all"), (f"{AG}/10-media-pipeline/virtual-camera","all"),
   (f"{FE}/08-feature-views/media-controls-ui","all")]),
]

STOP = {
 f"{FE}/02-connections-ui/connection-health", f"{FE}/02-connections-ui/project-switcher", f"{FE}/02-connections-ui/paired-devices-ui",
 f"{FE}/04-action-confirm-ui/plan-view", f"{FE}/04-action-confirm-ui/confirm-dialogs", f"{FE}/04-action-confirm-ui/audit-viewer",
 f"{BE}/01-agent-connections/agent-discovery-and-pairing",
 f"{AG}/01-runtime/module-loader", f"{AG}/04-action-executor/plan-confirm-execute", f"{AG}/04-action-executor/execution-profiles",
 f"{AG}/04-action-executor/destructive-actions", f"{AG}/04-action-executor/dry-run", f"{AG}/04-action-executor/audit-log",
 f"{AG}/08-response-modules/response", f"{AG}/12-tool-api/pairing-and-auth", f"{AG}/12-tool-api/remote-server",
 f"{AG}/13-cli-and-packaging/headless-confirmations", f"{IN}/multi-agent-tests",
}
# behavior-level splits: spec -> (inc1 behaviors, inc2 behaviors)
SPLIT = {
 f"{FE}/03-user-layer/alert-cards": ([1,2,4,6,7],[3,5]),
 f"{FE}/09-visual-views/globe-panels": ([1,2,3,4],[5]),
 f"{BE}/01-agent-connections/agent-client": ([6,7],[3]),
 f"{AG}/13-cli-and-packaging/commands": ([3],[6]),
 f"{IN}/end-to-end-tests": ([2,3,6],[4,7,9]),
}
INC1, INC2 = {}, {}
for step, rows in INC1_ALL.items():
    for sp,b,note in rows:
        if sp in SPLIT:
            b1,b2 = SPLIT[sp]
            INC1.setdefault(step,[]).append((sp,b1,note)); INC2.setdefault(step,[]).append((sp,b2,note))
        elif sp in STOP:
            INC2.setdefault(step,[]).append((sp,b,note))
        else:
            INC1.setdefault(step,[]).append((sp,b,note))
