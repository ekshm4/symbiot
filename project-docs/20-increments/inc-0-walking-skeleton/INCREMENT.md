# Increment 0 — Walking skeleton

**Status:** Not started · may start when the validation gate passes (D-061) and spikes S1, S2 and S10 pass
**Size:** 20 specs, 83 behaviors · **Time box:** 2–3 weeks (**NEEDS EK:** weekly hours)

## Goal
One kind of event flows end to end, from an installed package on a real machine into the App. It proves the pipe, the packaging and the contracts — not the features.

## What a user can do when this ships
Install a `.deb`, open the App, and watch programs start and stop on this machine in a live list. Run `symbiot status` and `symbiot events tail` on the command line.

## Build order inside this increment (D-063)

Frontend → backend → agent → integration. Each step builds against the contracts and mocks, so it can start before the next layer exists. Agent feasibility spikes run in parallel with step 1.

### Step 0 — Foundation tooling
- `tools/mocks/mock-agent` with the subset this increment needs: `system.hello`, `system.status`, `events.subscribe`, `events.query`, scenario replay (`00-foundation/mocks/mock-agent.md`).
- Fixture scenario `quiet_day` and the tool descriptors under `tools/fixtures/`.
- The App testkit (`app/src/testkit`) with fake services.

### Step 1 — Frontend
Screens first, against the testkit fakes and then `mock-agent` replaying fixtures. Nothing real is needed yet.

| Spec | Behaviors | Note |
|------|-----------|------|
| `01-frontend/01-ui-shell/ui-state-architecture` | all | store and slices the later screens plug into |
| `01-frontend/01-ui-shell/design-system-components` | 2–4, 6 | only the components these screens use; tokens, focus, labels, motion |
| `01-frontend/01-ui-shell/window-and-titlebar` | 1–4, 6 | frameless window, drag, buttons, resize |
| `01-frontend/01-ui-shell/navigation-and-tabs` | 1, 6 | one main tab; unknown view never crashes |
| `01-frontend/01-ui-shell/status-bar` | 1–2, 7 | CAPTURING/PAUSED/OFFLINE pill and latency |
| `01-frontend/03-user-layer/event-stream-view` | 1–2, 4–5 | live process events; pause; dropped counts |

### Step 2 — Backend (the App's Rust side)
Replaces the fakes at the contract boundary (`app-agent-protocol`, `tool-api`). The App now runs end to end against `mock-agent`.

| Spec | Behaviors | Note |
|------|-----------|------|
| `02-backend/01-agent-connections/agent-client` | 1–2, 4–5 | local socket only: hello, calls, subscriptions, timeouts |

### Step 3 — Agent (`symbiotd`)
Produces the same contract for real. `mock-agent` is swapped for the real Agent; the screens do not change.

| Spec | Behaviors | Note |
|------|-----------|------|
| `03-agent/01-runtime/process-and-privileges` | 1–2, 4–5, 7–8 | lock, kernel check, startup order, shutdown, systemd ready |
| `03-agent/01-runtime/config-system` | 1, 3 | defaults and file read |
| `03-agent/01-runtime/encrypted-storage` | 1–4, 8 | key, encryption, migrations, crash safety |
| `03-agent/01-runtime/health-and-metrics` | 1 | `system.status` for the pill and `symbiot status` |
| `03-agent/02-capture-core/redaction` | 2–4, 6–7 | secrets in command lines (P6 is a hard line, so it starts here) |
| `03-agent/02-capture-core/ebpf-process` | 1–5, 8 | exec/exit, lineage, args through the redactor |
| `03-agent/03-event-pipeline/event-queue` | 1–4 | non-blocking queue with priorities |
| `03-agent/03-event-pipeline/normalization` | 1–3, 6–7 | ids, sequence, batched storage, live publish |
| `03-agent/12-tool-api/local-socket-server` | 1–5, 7 | group-only socket, hello, limits |
| `03-agent/12-tool-api/tool-registry` | 1–3, 5 | list and validate tools |
| `03-agent/12-tool-api/event-subscriptions` | 1–3, 6 | live push with batching |
| `03-agent/13-cli-and-packaging/install-and-service` | 1–3, 5 | .deb, preflight, hardened unit, `symbiot doctor` |
| `03-agent/13-cli-and-packaging/commands` | 1–2, 8–9 | `symbiot status`, `events tail`, `--json`, plain fixes |

### Step 4 — Integration
No integration spec behaviors yet. The increment acceptance test below stands in for them: install on a clean Ubuntu 24.04 VM, start, see events.

### Fixtures and mocks used
`quiet_day` (normal activity), `flood` (queue limits), testkit fakes, `mock-agent`.

## Done when
- `sudo apt install ./symbiot*.deb` on a clean Ubuntu 24.04 VM, then opening the App, shows live process starts within 2 minutes.
- `symbiot status` is green and `symbiot events tail` streams the same events.
- Every pulled behavior has its named test passing in CI.
- Spikes S1, S2 and S10 have passed ([archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md)).

## Release
- Release notes in plain language: what is new, what is not there yet.
- Rollback: the previous package stays installable; `symbiot doctor` reports the version; data migrations are reversible or backed up first.
- Internal only: increment 0 goes to Ek's own machines, not to charter users.
- A fix week: the week after shipping is for fixing what charter users hit, not for new features (Cagan, ch. 25).
- Before release: `99-integration/release-checklist` items that apply to this slice, no demo code or fixtures in the package (D-057), and `80-go-to-market/trust/WHAT-LEAVES-YOUR-MACHINE.md` still true.

## After this increment
Increment 1 builds on this skeleton. Nothing here is thrown away.

---
*Behaviors are the numbered items under `## Behavior` in each spec's `product.md`. "all" means every behavior in that spec. A behavior belongs to exactly one increment or one return-queue group (`tools/docs/check_docs.py` checks this). The build prompt is `prompts/build/build-kickoff-increment.md`.*
