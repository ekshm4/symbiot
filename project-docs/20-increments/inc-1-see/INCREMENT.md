# Increment 1 — See

**Status:** Not started · after increment 0
**Size:** 49 specs, 215 behaviors · **Time box:** 6–8 weeks (**NEEDS EK:** weekly hours)

## Goal
A user sees what every program on the laptop talks to, on the Globe and per program, and gets plain-language alerts with evidence and an Explain button. Read-only: nothing can be changed yet.

## What a user can do when this ships
Amani installs Symbiot on a laptop, sees the live Globe and the per-program list, opens a flagged connection, reads why it was flagged in one sentence, and asks Explain (local model by default). The status bar shows nothing leaves the machine.

## Build order inside this increment (D-063)

Frontend → backend → agent → integration. Each step builds against the contracts and mocks, so it can start before the next layer exists. Agent feasibility spikes run in parallel with step 1.

### Step 0 — Foundation tooling
- `mock-agent` gains alerts, `destinations.*`, `network.process_rollup` and `lookups` from the scenarios below.
- `mock-llm` scripts for Explain.

### Step 1 — Frontend
Screens first, against the testkit fakes and then `mock-agent` replaying fixtures. Nothing real is needed yet.

| Spec | Behaviors | Note |
|------|-----------|------|
| `01-frontend/01-ui-shell/design-system-components` | 1, 5 | the full component set and visual tests |
| `01-frontend/01-ui-shell/window-and-titlebar` | 5 | close to tray |
| `01-frontend/01-ui-shell/navigation-and-tabs` | 2, 4–5 | shortcuts, jump menu, history |
| `01-frontend/01-ui-shell/status-bar` | 3, 5–6 | NOTHING LEAVES badge, paused banner, theme and Pro |
| `01-frontend/03-user-layer/event-stream-view` | 3, 6 | filters, open details |
| `01-frontend/03-user-layer/alert-cards` | 1–2, 4, 6–7 |  |
| `01-frontend/03-user-layer/details-view` | all |  |
| `01-frontend/03-user-layer/plain-summaries` | all |  |
| `01-frontend/03-user-layer/risk-levels` | all |  |
| `01-frontend/03-user-layer/onboarding` | 1–3, 5–6 | step 4 checks wait for the scanners |
| `01-frontend/05-ai-ui/model-settings-ui` | all | local vs cloud, test task T5 |
| `01-frontend/09-visual-views/globe` | all |  |
| `01-frontend/09-visual-views/globe-panels` | 1–4 | hop path (6, 7) waits for D-045 and spike S11 |
| `01-frontend/09-visual-views/services-tree` | 1, 5–6 | malware, quarantine and scan actions wait for their modules |
| `01-frontend/05-ai-ui/assistant-panel` | 1–4, 6–10 | global assistant, read-only (D-067); plan card (5) in inc-2 |

### Step 2 — Backend (the App's Rust side)
Replaces the fakes at the contract boundary (`app-agent-protocol`, `tool-api`). The App now runs end to end against `mock-agent`.

| Spec | Behaviors | Note |
|------|-----------|------|
| `02-backend/01-agent-connections/agent-client` | 6–7 | confirm as human, reconnect, key isolation |
| `02-backend/02-ai-engine/ai-runtime` | all |  |
| `02-backend/02-ai-engine/llm-providers` | all |  |
| `02-backend/02-ai-engine/model-router` | all |  |
| `02-backend/02-ai-engine/explain-this` | all |  |
| `02-backend/02-ai-engine/privacy-guard` | all | P1 and P6 for any cloud model |
| `02-backend/02-ai-engine/prompt-injection-defense` | all | P5 is a hard line |
| `02-backend/02-ai-engine/model-adapter` | all | the agent adapts to the model (D-068) |
| `02-backend/02-ai-engine/copilot` | 6 | ask/answer runs as Copilot with read tools only (D-067) |

### Step 3 — Agent (`symbiotd`)
Produces the same contract for real. `mock-agent` is swapped for the real Agent; the screens do not change.

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/01-runtime/process-and-privileges` | 3, 6 | capability drop, reload |
| `03-agent/01-runtime/config-system` | 2, 4–7 |  |
| `03-agent/01-runtime/encrypted-storage` | 5–7 |  |
| `03-agent/01-runtime/health-and-metrics` | 2–5 |  |
| `03-agent/02-capture-core/redaction` | 1, 5 | headers, custom rules |
| `03-agent/02-capture-core/ebpf-process` | 6–7 | hashes, container ids |
| `03-agent/02-capture-core/ebpf-network` | all |  |
| `03-agent/02-capture-core/ebpf-dns` | all |  |
| `03-agent/02-capture-core/performance-budget` | all |  |
| `03-agent/03-event-pipeline/event-queue` | 5–6 |  |
| `03-agent/03-event-pipeline/normalization` | 4–5 |  |
| `03-agent/03-event-pipeline/enrichment` | all |  |
| `03-agent/03-event-pipeline/known-destinations-cache` | all |  |
| `03-agent/03-event-pipeline/process-network-rollup` | all |  |
| `03-agent/03-event-pipeline/rules-engine` | 1–5, 7, 9–10 | ML and label rules (6, 8) wait for the ML engine |
| `03-agent/12-tool-api/local-socket-server` | 6 |  |
| `03-agent/12-tool-api/tool-registry` | 4 |  |
| `03-agent/12-tool-api/event-subscriptions` | 4–5 |  |
| `03-agent/13-cli-and-packaging/install-and-service` | 4 | clean uninstall |
| `03-agent/13-cli-and-packaging/commands` | 3 | alerts, tools |
| `03-agent/13-cli-and-packaging/cli-output-design` | all |  |

### Step 4 — Integration
Proves the whole slice on real machines and prepares the release.

| Spec | Behaviors | Note |
|------|-----------|------|
| `99-integration/agent-app-wiring` | all | registries cover the modules of this increment; reworded at Pass C |
| `99-integration/end-to-end-tests` | 2–3, 6 |  |
| `99-integration/packaging` | all | distro list trimmed at Pass C if needed |
| `99-integration/release-checklist` | all |  |

### Fixtures and mocks used
`globe_session`, `destinations_mix`, `process_rollup`, `sysupd_exfil` (alert only), `quiet_day`, `flood`, mock-llm `explain` and `prompt_injection` scripts.

## Done when
- At least 6 charter users run it on their real laptops for 2 weeks.
- Prototype test tasks T1, T2, T3 and T5 reach ≥ 80% success with the real App.
- No data leaves by default: checked with `ss`/`tcpdump` against `WHAT-LEAVES-YOUR-MACHINE.md`.
- The capture and pipeline budgets hold on the reference laptop.

## Release
- Release notes in plain language: what is new, what is not there yet.
- Rollback: the previous package stays installable; `symbiot doctor` reports the version; data migrations are reversible or backed up first.
- A fix week: the week after shipping is for fixing what charter users hit, not for new features (Cagan, ch. 25).
- Before release: `99-integration/release-checklist` items that apply to this slice, no demo code or fixtures in the package (D-057), and `80-go-to-market/trust/WHAT-LEAVES-YOUR-MACHINE.md` still true.

## After this increment
Increment 2 adds actions and the server. Feedback from this increment re-ranks the return queue.

---
*Behaviors are the numbered items under `## Behavior` in each spec's `product.md`. "all" means every behavior in that spec. A behavior belongs to exactly one increment or one return-queue group (`tools/docs/check_docs.py` checks this). The build prompt is `prompts/build/build-kickoff-increment.md`.*
