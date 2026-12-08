# Component Library

The shared UI components every App section uses. Owned by `01-frontend/01-ui-shell`;
other App sections may request new components through the planning agent
but must not fork existing ones. All use `design-tokens.md`.

| Component | Purpose | Key props | Prototype reference |
|-----------|---------|-----------|---------------------|
| `TitleBar` | custom window bar (drag region, window buttons, tabs slot, status slot) | `tabs`, `status` | top bar with SYMBIOT wordmark |
| `ProjectSwitcher` | pick project/Agent | `projects`, `active` | "{{project}} ▾ CONNECTED PROJECTS" |
| `StatusPill` | capture / connection state | `state: capturing|paused|offline`, `latencyMs` | CAPTURING / PAUSED |
| `LocalBadge` | "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE" | `mode: local|cloud` | badge |
| `RiskBadge` | `FYI` / `WATCH` / `ACT NOW` | `level` | — |
| `LabelChip` | `NORMAL` / `SUSPICIOUS` / `ANOMALY` / `EXCLUDE` | `label`, `selectable` | labeling table |
| `Button` | actions | `variant: primary|ghost|danger|quiet`, `size` | APPROVE, APPLY, RUN NEXT STEP |
| `IconButton` | small actions | `icon`, `label` (required for a11y) | ✕ ＋ − ⌫ |
| `Toggle` | on/off | `checked`, `label` | privacy switches |
| `Slider` | numeric | `min`, `max`, `step`, `unit` | blur strength, gain, frame delay |
| `Segmented` | small option set | `options` | NONE / BLUR / REPLACE |
| `Tabs` | view navigation | `items`, `active` | PIPELINE · GLOBE · TRAFFIC … |
| `CommandPalette` | search + run anything (every tool) | `commands` | — (Warp pattern) |
| `Panel` | titled container | `title`, `actions` | panels |
| `DataTable` | sortable rows, selection | `columns`, `rows`, `selectable` | traffic table, labeling table |
| `KeyValueList` | property lists | `items` | request detail, node props |
| `EventRow` | one event line in a stream | `event` | event stream |
| `AlertCard` | plain summary + actions + details toggle | `alert` | "ANOMALY FLAGGED — SHELL" card |
| `PlanView` | plan steps with states + destructive tags | `plan` | AGENT — PLAN → CONFIRM → EXECUTE |
| `ConfirmDialog` | what / undo / confirm | `title`, `what`, `reversible`, `onConfirm` | — |
| `TerminalBlock` | command + output block | `block` | `❯ ls -la` block with `table · exit 0 · 88 ms` |
| `TerminalInput` | prompt input with NL routing hint | `placeholder` | "run a command — or just say what you want" |
| `RedactedValue` | masked secret + "REDACTED BEFORE WRITE" | `reason` | AWS env block |
| `DiffView` | code diff with plain explanation | `changeSet` | — |
| `CanvasNode` | graph node with ports, badge, sub | `node` | canvas nodes |
| `CanvasEdge` | animated edge | `active` | dashed flowing edges |
| `Modal` | dialogs | `title`, `onClose` | EDIT VIDEO / EDIT AUDIO |
| `Toast` | transient notice | `kind` | — |
| `EmptyState` | nothing yet + how to fill | `title`, `hint`, `action` | — |
| `ModelBadge` | which model answered + Local/Cloud | `model`, `locality` | — |
| `ProgressSteps` | numbered pipeline | `steps` | 01 EXPORT DATASET · 02 TRAIN |
| `AgentHealthStrip` | "is Symbiot itself OK?" strip under the title bar | `state: healthy|attention|integrity`, `reason` | — (rebuild) |
| `HopChain` | measured route as country pills, unusual hop highlighted | `route` | — (rebuild) |
| `ProcessRollupRow` | program · connections · ok/watch/flagged bar · verdict line | `rollup` | "Chrome · 45 connections · clean" (rebuild) |
| `DestinationRow` | endpoint row with history badge | `destination` | "Sofia · FLAGGED · node (pid 3990) · 91.207.4.18" (rebuild) |
| `HistoryBadge` | "first seen today" / "seen n times · last t ago" | `record` | — (rebuild) |
| `OutboundBadge` | amber status-bar badge for anything sending traffic out | `kind: deep_inspection|route_probes|cloud_sources|cloud_ai|remote` | LocalBadge sibling (rebuild) |
| `ConsentPanel` | full-disclosure consent with acknowledgement gate | `items`, `ackText`, `onConfirm` | — (rebuild) |
| `NotebookCell` | Markdown or command cell with Run | `cell` | — (rebuild) |
| `CachedLabel` | "cached · as of 14:02" | `at` | — (rebuild) |

## Rules

1. Every interactive component is keyboard reachable and has a visible
   focus ring (`--hot` 2 px).
2. Every icon-only control has an accessible label.
3. Uppercase mono labels are presentation only; screen-reader text is
   normal case.
4. Components never call the Agent directly; they receive data and emit
   intents through their view's state slice.
