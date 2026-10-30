# Increment 2 — Stop, and the server

**Status:** Not started · after increment 1
**Size:** 25 specs, 123 behaviors · **Time box:** 4–6 weeks (**NEEDS EK:** weekly hours)

## Goal
A user can act safely — block a destination, stop a program — always through PLAN → CONFIRM → EXECUTE with dry run, undo and audit, and can watch a server from the laptop.

## What a user can do when this ships
Amani blocks the flagged connection from the Globe panel, sees exactly what will change and how to undo it, confirms, and finds it in the audit log. Then pairs the VPS with a one-time code and sees both machines in the project switcher; on the server, confirms a plan from the CLI.

## Build order inside this increment (D-063)

Frontend → backend → agent → integration. Each step builds against the contracts and mocks, so it can start before the next layer exists. Agent feasibility spikes run in parallel with step 1.

### Step 0 — Foundation tooling
- `mock-agent` plan lifecycle with gates from the built-in profiles, and `--role viewer` for permission tests.
- A second `mock-agent` instance acting as the remote server.

### Step 1 — Frontend
Screens first, against the testkit fakes and then `mock-agent` replaying fixtures. Nothing real is needed yet.

| Spec | Behaviors | Note |
|------|-----------|------|
| `01-frontend/02-connections-ui/connection-health` | all |  |
| `01-frontend/02-connections-ui/project-switcher` | all | laptop + server |
| `01-frontend/02-connections-ui/paired-devices-ui` | all | see and revoke paired Apps |
| `01-frontend/03-user-layer/alert-cards` | 3, 5 |  |
| `01-frontend/04-action-confirm-ui/plan-view` | all |  |
| `01-frontend/04-action-confirm-ui/confirm-dialogs` | all |  |
| `01-frontend/04-action-confirm-ui/audit-viewer` | all |  |
| `01-frontend/09-visual-views/globe-panels` | 5 | hop path (6, 7) waits for D-045 and spike S11 |
| `01-frontend/05-ai-ui/assistant-panel` | 5 | plan card → Review plan (D-067) |

### Step 2 — Backend (the App's Rust side)
Replaces the fakes at the contract boundary (`app-agent-protocol`, `tool-api`). The App now runs end to end against `mock-agent`.

| Spec | Behaviors | Note |
|------|-----------|------|
| `02-backend/01-agent-connections/agent-client` | 3 | confirm as human, reconnect, key isolation |
| `02-backend/01-agent-connections/agent-discovery-and-pairing` | all |  |
| `02-backend/02-ai-engine/copilot` | 5 | plan drafts for the assistant (D-067) |

### Step 3 — Agent (`symbiotd`)
Produces the same contract for real. `mock-agent` is swapped for the real Agent; the screens do not change.

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/01-runtime/module-loader` | all | response is a module |
| `03-agent/04-action-executor/plan-confirm-execute` | all |  |
| `03-agent/04-action-executor/execution-profiles` | all | built-in profiles; the editor screen waits |
| `03-agent/04-action-executor/destructive-actions` | all |  |
| `03-agent/04-action-executor/dry-run` | all |  |
| `03-agent/04-action-executor/audit-log` | all |  |
| `03-agent/08-response-modules/response` | all | block, stop, undo |
| `03-agent/12-tool-api/pairing-and-auth` | all | laptop ↔ server |
| `03-agent/12-tool-api/remote-server` | all |  |
| `03-agent/13-cli-and-packaging/commands` | 6 | alerts, tools |
| `03-agent/13-cli-and-packaging/headless-confirmations` | all | confirm plans on the server |

### Step 4 — Integration
Proves the whole slice on real machines and prepares the release.

| Spec | Behaviors | Note |
|------|-----------|------|
| `99-integration/end-to-end-tests` | 4, 7, 9 |  |
| `99-integration/multi-agent-tests` | 1–5 |  |

### Fixtures and mocks used
`sysupd_exfil` (block and stop plans), `docker_cleanup` (plan view with a destructive step), `quiet_day`.

## Done when
- Charter users block and undo a real destination and pair a real server; tasks T4, T6 and T7 reach ≥ 80%.
- Every action appears in the audit log and `audit.verify` is `ok`.
- Multi-machine and permission end-to-end tests pass.
- This completes **v1** (increments 0–2). The L1 demo and launch work (`10-discovery/DEMO-BUILD.md`, Wave 2 documents) use this build.

## Release
- Release notes in plain language: what is new, what is not there yet.
- Rollback: the previous package stays installable; `symbiot doctor` reports the version; data migrations are reversible or backed up first.
- A fix week: the week after shipping is for fixing what charter users hit, not for new features (Cagan, ch. 25).
- Before release: `99-integration/release-checklist` items that apply to this slice, no demo code or fixtures in the package (D-057), and `80-go-to-market/trust/WHAT-LEAVES-YOUR-MACHINE.md` still true.

## After this increment
v1 is complete. The next increment is pulled from the return queue with `prompts/planning/pull-next-increment.md`.

---
*Behaviors are the numbered items under `## Behavior` in each spec's `product.md`. "all" means every behavior in that spec. A behavior belongs to exactly one increment or one return-queue group (`tools/docs/check_docs.py` checks this). The build prompt is `prompts/build/build-kickoff-increment.md`.*
