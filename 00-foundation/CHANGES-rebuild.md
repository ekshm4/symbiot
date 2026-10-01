# Changes made in the rebuild (2026-09-29)

The spec set was reorganised and extended after a review with the owner.
Nothing from the original 122 specs was removed; every original file is in
the new tree (mapping in `COVERAGE.md`) and the pre-split briefs are kept in
`00-foundation/archive/`.

## 1. New order (D-044, Accepted)
- `00-shared` → `00-foundation`.
- App screens → `01-frontend/`; the App's Rust side → `02-backend/`;
  `symbiotd` → `03-agent/` (13 sections in build order; `agent/13-cli` is now
  `13-cli-and-packaging`); `99-integration/` unchanged.
- Split sections: `app/02-connection-manager` → `01-frontend/02-connections-ui`
  + `02-backend/01-agent-connections`; `app/05-ai-layer` → `01-frontend/05-ai-ui`
  + `02-backend/02-ai-engine`; `app/06-coding-agent` →
  `01-frontend/06-terminal-and-coding-ui` + `02-backend/03-coding-runtime`
  (`terminal-blocks` keeps its PTY module; `diff-and-checkpoints` keeps
  `workspace/checkpoints.rs`).
- Doc paths inside every file were rewritten to the new locations. Short
  aliases such as `03-agent/03` or `app/05` still appear in some prose and
  mean the same sections (alias table in `COVERAGE.md`).

## 2. New specs (30)
- **Agent (6):** `03-event-pipeline/known-destinations-cache`,
  `process-network-rollup`, `hop-path-routes` (D-045); 
  `06-assessment-modules/compliance-mapping` (D-046);
  `07-collection-modules/cloud-integrations` (D-047);
  `13-cli-and-packaging/cli-output-design`.
- **Backend (2):** `04-local-app-data/saved-commands-store` (D-050),
  `ui-cache-and-checkpoints`.
- **Frontend (22):** `01-ui-shell/agent-health-strip`;
  `02-connections-ui/paired-devices-ui`;
  `06-terminal-and-coding-ui/saved-commands-and-notebooks`;
  `08-feature-views/watched-apps-ui`, `deep-inspection-consent`,
  `doh-settings-ui`, `compliance-view`; `09-visual-views/globe-panels`;
  `10-module-detail-views/*` (10 specs, including `system-inventory-view`); `11-settings/execution-profiles-ui`,
  `storage-and-retention`, `route-probing-settings`, `cloud-integrations-settings`.

## 3. Updated specs
- `09-visual-views/globe` — rewritten: verdict colors, new vs repeat
  connection animation, counters, flood bundling, GeoIP-missing and
  reduced-motion states; side panel moved to `globe-panels` (the spec
  template limits a spec to about 10 behaviors).
- `09-visual-views/services-tree` — network sub-line per process; row menu
  (scan, stop, force stop).
- `01-ui-shell/status-bar` — amber outbound badges (deep inspection, route
  probes, cloud sources).
- `08-feature-views/modules-ui` — links to the module detail views and compliance.
- `08-feature-views/privacy-policies-ui` — "Turn on deep inspection" now opens
  the consent screen (the only place interception can be enabled); delete a custom policy.
- `08-feature-views/media-controls-ui` — turn the virtual camera and mic off.
- `08-feature-views/ml-labeling-ui` — label stats, cancel training, retire and delete models.
- `99-integration/agent-app-wiring` — registries now list the frontend and backend sections and the new Agent modules.
- `99-integration/end-to-end-tests` — Globe flagged-destination, deep
  inspection and headless CLI e2e tests.
- Every spec's `**Section:**` header now names its real folder.

## 4. Foundation changes
- `contracts/event-schema.md` 1.1.0 (additive): category `cloud`,
  `cloud.*` fields, `destination.route.*` (only with route probing), new tags.
- `contracts/storage-api.md` 1.1.0 (additive): `destinations` store.
- `contracts/operator-permissions.md` 1.3.0: AI-forbidden rebuild tools,
  categories for new write tools.
- `design/component-library.md`: AgentHealthStrip, HopChain,
  ProcessRollupRow, DestinationRow, HistoryBadge, OutboundBadge,
  ConsentPanel, NotebookCell, CachedLabel.
- `design/motion-and-states.md`: outbound-on, cached, integrity-at-risk,
  first-time destination states.
- `mocks/fixtures.md`: 11 new scenarios.
- `decisions-log.md`: D-044 (Accepted), D-045, D-046, D-047, D-050, D-051
  (Proposed), D-048 and D-049 (Rejected), D-052 (Deferred).
- `glossary.md`, `definition-of-ready.md` (tool-coverage check),
  `tech-stack.md`, `architecture.md` (§9–§11), `reference-map.md`
  (Wireshark map, network-map pitch map, Warp additions),
  `agent-handoff-guide.md` (new section IDs and build diagram), `README.md`.
- New: `AGENT-VS-WAZUH.md`, `diagrams/` (5 Mermaid diagrams),
  `01-frontend/DESIGN-BRIEF.md`, `03-agent/AGENT-LIFECYCLE.md`, group
  READMEs, top-level `README.md`, `COVERAGE.md`, `DECISIONS-NEEDED.md`.

## 5. Why
- Every Agent tool now has a screen or an explicit palette-only mark; the
  audit found 90 of 155 tools with no screen before the rebuild; after it, 169 of 170 tools are called by a screen and `ml.score_event` is palette-only on purpose.
- The Globe design (live map, per-program list, why-flagged, hop chain) and
  the Wireshark-style Deep Inspection Console needed specs behind them.
- The Agent needed to be visible as a product of its own — its health, its
  lifecycle and its headless CLI output — as a Wazuh-agent equivalent.
