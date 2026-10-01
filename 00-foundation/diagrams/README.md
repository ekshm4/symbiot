# Diagrams

Mermaid sources for how Symbiot works. They render on GitHub and in most
Markdown viewers; `mmdc` (mermaid-cli) turns them into SVG. In the flowcharts,
teal dashed outlines mark parts added in the rebuild and amber dotted outlines
mark parts that wait on a Proposed decision.

| File | Shows | Grounded in |
|------|-------|-------------|
| `01-agent-data-path.mmd` | How an observation becomes an alert: eBPF/fanotify/udev and modules → redactor → queue → normalize → enrich (GeoIP, ASN, IOC, first-seen) → encrypted store → rules + MITRE and ML scoring → alerts → Tool API → App, CLI, remote App. Includes the known-destinations cache, process rollup and opt-in hop-path routes. | `architecture.md` §3, `contracts/agent-internal-interfaces.md`, `03-agent/03-event-pipeline` |
| `02-agent-control-path.mmd` | One door for every change: every actor → Tool API (authenticate, name the actor) → reads straight to the ToolRouter, writes → PLAN → execution profile → CONFIRM by a human when destructive → EXECUTE → module → machine, with a hash-chained audit log. | `architecture.md` §4, `contracts/operator-permissions.md`, `03-agent/04-action-executor`, `03-agent/12-tool-api` |
| `03-agent-lifecycle.mmd` | `symbiotd` from systemd start to "protecting": lock, kernel check, fixed start order, probes attach, capability drop, socket, READY=1; 30-second self-check, SIGHUP reload, SIGTERM shutdown. | `03-agent/01-runtime/process-and-privileges`, `self-protection`, `03-agent/AGENT-LIFECYCLE.md` |
| `04-app-backend.mmd` | The App's Rust side: webview holds no secrets; Agent connections over Unix socket or pinned mTLS; AI engine and provider adapters (local over localhost, cloud opt-in and redacted); coding runtime sandbox that cannot reach the symbiotd socket; local app data. | `contracts/app-feature-interface.md`, `02-backend/*`, D-042 |
| `05-operator-flow.mmd` | An AI action end to end ("clean up docker images older than 30 days"): read tools run, the write call becomes a plan draft, only a human confirm executes it, and the run is recorded with `ai.record`. | `02-backend/02-ai-engine/ai-runtime`, `01-frontend/04-action-confirm-ui/plan-view` |

A published, rendered copy of these five diagrams lives in the owner's
artifact "Symbiot Architecture Diagrams".
