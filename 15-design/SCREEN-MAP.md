# Screen map

**Design version:** v2 (`versions/symbiot-desktop-v2.html`) · updated 2026-10-02

Every screen or panel in the design, the specs behind it, the increment that builds it, and whether the design and specs agree. `prompts/design/design-to-specs.md` updates this file for each new design version.

Status values: `v2 matches` · **spec needs refresh** · **not in vN yet** · designed ahead of its increment (fine; nothing is built until its increment).

| Screen / panel | Specs | Built in | Status |
|---|---|---|---|
| App shell: title bar, machine switcher, search | `01-frontend/01-ui-shell/window-and-titlebar`<br>`01-frontend/02-connections-ui/project-switcher`<br>`01-frontend/01-ui-shell/command-palette` | inc-0 / inc-1 (palette: queue #4) | v2 matches; brand mark missing |
| Sidebar navigation (grouped) | `01-frontend/01-ui-shell/navigation-and-tabs` | inc-0 / inc-1 | **spec needs refresh**: spec describes top tabs; v2 uses a grouped sidebar |
| Status bar | `01-frontend/01-ui-shell/status-bar` | inc-0 / inc-1 | v2 matches; move the Prototype label into it |
| Needs you drawer | `01-frontend/03-user-layer/alert-cards` | inc-1 | v2 has the bell; drawer tabs added with the assistant |
| Assistant panel (Ask, Ctrl J) | `01-frontend/05-ai-ui/assistant-panel`<br>`02-backend/02-ai-engine/model-adapter` | inc-1 (plan card: inc-2) | **not in v2 yet**: run the assistant prompt |
| Home | `01-frontend/03-user-layer/alert-cards`<br>`01-frontend/03-user-layer/risk-levels`<br>`01-frontend/03-user-layer/plain-summaries` | inc-1 | **spec needs refresh**: KPI cards, activity chart, top programs and destinations by country have no spec yet |
| Alert detail + Explain | `01-frontend/03-user-layer/details-view`<br>`02-backend/02-ai-engine/explain-this` | inc-1 | v2 matches |
| Globe | `01-frontend/09-visual-views/globe`<br>`01-frontend/09-visual-views/globe-panels` | inc-1 (hop path: queue #9) | v2 matches; map should fill the center |
| Services tree | `01-frontend/09-visual-views/services-tree` | inc-1 | v2 matches |
| Core, River | `01-frontend/09-visual-views/core`<br>`01-frontend/09-visual-views/river` | queue #13 | designed ahead of its increment |
| Event stream | `01-frontend/03-user-layer/event-stream-view` | inc-0 / inc-1 | v2 matches |
| Plans + confirm | `01-frontend/04-action-confirm-ui/plan-view`<br>`01-frontend/04-action-confirm-ui/confirm-dialogs` | inc-2 | v2 matches |
| Rules | `01-frontend/08-feature-views/rules-ui` | queue #7 | designed ahead of its increment |
| Audit log | `01-frontend/04-action-confirm-ui/audit-viewer` | inc-2 | v2 matches |
| Deep inspection, Privacy policies | `01-frontend/08-feature-views/traffic-inspector-ui`<br>`01-frontend/08-feature-views/privacy-policies-ui`<br>`01-frontend/08-feature-views/deep-inspection-consent` | queue #8 | designed ahead of its increment |
| Modules | `01-frontend/08-feature-views/modules-ui` | queue #7 | designed ahead of its increment |
| Review & label, Training | `01-frontend/08-feature-views/ml-labeling-ui` | queue #12 | designed ahead of its increment |
| Terminal, Diff & checkpoints | `01-frontend/06-terminal-and-coding-ui/terminal-blocks`<br>`01-frontend/06-terminal-and-coding-ui/diff-and-checkpoints` | queue #4 | designed ahead of its increment |
| Canvas | `01-frontend/07-canvas-builder/node-graph` | queue #13 | designed ahead of its increment |
| Connections / add a machine | `01-frontend/02-connections-ui/paired-devices-ui`<br>`02-backend/01-agent-connections/agent-discovery-and-pairing` | inc-2 | check in v2 |
| Model settings | `01-frontend/05-ai-ui/model-settings-ui` | inc-1 | **spec needs refresh**: show the model profile and eval scores (D-068) |
