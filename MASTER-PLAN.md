# Symbiot Master Plan

**Status:** Proposed · 2026-10-01 · owner: Ek
**What this is:** the single plan that guides how this repo, its starting
documents and its prompts get regenerated. Nothing here moves or deletes a
file. Pass A (§8) does the work once Ek approves.

---

## 1. Where we are and what changed

| We had | We learned | So now |
|--------|------------|--------|
| 152 detailed specs; "everything in the prototype is in scope" (D-014) | One part-time founder can't build all of it before anyone uses it (over-engineering) | Build in **increments** that users can install. The rest waits in a ranked **return queue**. |
| Build plan: all 28 sections in parallel against mocks, then wire together (D-008, handoff guide §6) | Nothing works for a real user until nearly everything is done (big bang) | Start with a **walking skeleton**, then add thin slices end to end through Agent, backend and App. |
| Specs written before any user was asked | Value, usability and fit are untested (Cagan, *Inspired*) | **Discovery first** (`70-discovery/`), and the evidence decides what's built next. |
| Prompts scattered: design brief, handoff guide, Ops prompts | Agents act on prompts, not on the plan | **One `prompts/` folder**, every prompt tied to an increment or a task. |

**Principle of this plan: regenerate the frame, keep the bricks.**

- The specs, contracts, mocks and diagrams are kept.
- The structure, the starting documents and the prompts are regenerated.
- A spec gets rewritten only when its increment is pulled, using what users
  have taught us by then.

## 2. Decisions this plan proposes

These get D-numbers when Pass A writes them into `00-foundation/decisions-log.md`.

| # | Proposal | Changes |
|---|----------|---------|
| PD-1 | **Build by increments.** Increment 0 is a walking skeleton. Each increment is a thin slice through all three layers, installable by charter users, shipped with release notes and rollback, followed by one week of fixes. | amends D-008 (batch order → increment order); rewrites handoff guide §6 |
| PD-2 | **Phased scope.** Every specced feature stays in the product. v1 = increments 0 and 1. Everything else waits in the return queue until evidence pulls it. | amends D-014 (Accepted) |
| PD-3 | **Spec library + increments.** Specs stay where they are, as a library. An increment pulls specs, or **numbered behaviors of a spec**, by path. A spec is build-ready only while its increment is active. | adds a check to `definition-of-ready.md` |
| PD-4 | **One prompts folder.** Every prompt an agent runs lives in `prompts/`, says which increment or task it serves, and names its inputs, outputs and approval gate. | moves the Ops prompts; the design brief gets a prototype-only (L0) version |

They work with the Wave 1 proposals:

- D-059: ranked principles
- D-061: freeze scope after testing
- D-062: the persona

## 3. The operating model

```mermaid
flowchart TB
  D[Discovery: interviews, L0 prototype, spikes] --> G{Validation gate}
  G -- fail --> P[Pivot options]
  G -- pass --> I0[Increment 0: walking skeleton]
  I0 --> I1[Increment 1: see and stop]
  I1 --> S[Ship to charter users]
  S --> L[Learn: feedback, metrics, worry list]
  L --> Q[Rank the return queue by evidence]
  Q --> N[Pull next increment: rewrite its specs, then build]
  N --> S
```

**Guardrail against over-engineering.** Until increment 1 ships:

- Every week, user contact (interviews, tests, charter check-ins) must take
  at least as many hours as document work.
- The Ops Agent's T6 metrics report tracks both.

## 4. Target repo structure

```
symbiot-docs/
├── README.md                 REGENERATE: where we are, what to read, what's active
├── MASTER-PLAN.md            this file
├── SECURITY.md               keep
├── COVERAGE.md               REGENERATE: adds each spec's status (inc-0 / inc-1 / queued)
├── DECISIONS-NEEDED.md       regenerate (script)
├── 00-foundation/            keep the contracts, mocks, diagrams and design tokens
│   ├── vision.md             EDIT: v1 focus line (persona, wedge)
│   ├── principles.md         keep (Wave 1 ranking)
│   ├── decisions-log.md      ADD PD-1 to PD-4; amend D-008 and D-014
│   ├── definition-of-ready.md  ADD "belongs to the active increment"
│   ├── agent-handoff-guide.md  REGENERATE §6 (increment order) + kickoff
│   └── BUILD-PLAN.md         NEW: increments, return queue, release rhythm
├── 10-discovery/             RENAMED from 70-discovery so it reads first; contents kept
├── 20-increments/            NEW
│   ├── README.md             how increments work; which one is active
│   ├── inc-0-walking-skeleton/INCREMENT.md
│   ├── inc-1-see-and-stop/INCREMENT.md
│   └── RETURN-QUEUE.md       ranked groups, each with its return trigger
├── 01-frontend/              keep as the spec library (DESIGN-BRIEF stays as the full reference)
├── 02-backend/               keep as the spec library
├── 03-agent/                 keep as the spec library
├── prompts/                  NEW: every prompt in one place
│   ├── README.md             index: prompt → purpose → inputs → outputs → gate
│   ├── design/               claude-design-L0.md (NEW), claude-design-full.md (from DESIGN-BRIEF)
│   ├── build/                build-kickoff-increment.md (NEW), spike-runner.md (NEW)
│   ├── discovery/            interview-synthesis.md, prototype-round-review.md (NEW)
│   ├── planning/             pull-next-increment.md (NEW), spec-refresh.md (NEW)
│   └── ops/                  T1 to T10 (moved from 90-operations/prompts)
├── 80-go-to-market/          keep (trust docs now; Wave 2 docs after the gate)
├── 90-operations/            keep OPS-AGENT.md (points to prompts/ops)
├── 99-integration/           keep; release-checklist gains per-increment release items
└── tools/docs/               EXTEND check_docs.py (§7)
```

**Why the spec folders don't move:** 925 named tests, the Test Tracker
slugs and every cross-reference depend on their paths. Increments point at
them instead.

## 5. Increments

### 5.1 Increment 0: walking skeleton (time box 2–3 weeks)

**Goal:** one event type flows end to end, on a real machine, from an
installed package. It proves the pipe, not the features.

| Layer | Pulls (spec → behaviors) |
|-------|--------------------------|
| Agent | `03-agent/01-runtime/process-and-privileges` (start, lock, kernel check), `config-system` (defaults only), `encrypted-storage` (key, open, migrations) · `03-agent/02-capture-core/ebpf-process` (exec/exit) · `03-agent/03-event-pipeline/event-queue`, `normalization` · `03-agent/12-tool-api/local-socket-server`, `tool-registry`, `event-subscriptions` · `03-agent/13-cli-and-packaging/install-and-service` (.deb + systemd), `commands` (`symbiot status`) |
| Backend | `02-backend/01-agent-connections/agent-client` (local socket only) |
| App | `01-frontend/01-ui-shell/window-and-titlebar`, `ui-state-architecture`, `design-system-components` (the components used), `status-bar` (agent pill only) · `01-frontend/03-user-layer/event-stream-view` (process events only) |

**Done when:**

- `sudo apt install ./symbiot*.deb` on a clean Ubuntu 24.04 shows live
  process starts in the App within 2 minutes.
- `symbiot status` is green.
- Spikes S1, S2 and S10 have passed.

Pass A fills in the exact behavior numbers in `INCREMENT.md`.

### 5.2 Increment 1: "see and stop" (v0.1, time box ~12 weeks part-time)

**Goal:** Amani installs it on a laptop and a server. They see what every
program talks to, read a plain sentence about anything unusual, and block
it safely with an undo.

- **Scope:** the 49-spec slice (324 behaviors, about a third of the set).
  - **Agent:** runtime basics; capture of process, network and DNS, plus
    redaction and the performance budget; the event pipeline (queue,
    normalization, enrichment, known destinations, process rollup, rules);
    plan/confirm/execute, audit and dry run; `response` (block, stop);
    the Tool API (local, pairing, remote); the CLI.
  - **Backend:** agent client, discovery and pairing; explain-this,
    providers and the privacy guard.
  - **App:** the shell, connections, the user layer, plan/confirm/audit,
    the Globe, Globe panels and Services Tree.
- **Depends on:** the validation gate passing (D-061). The H3 result picks
  the wedge: if "AI agent watching" wins, increment 1 is re-cut around it
  before building.
- **Done when:**
  - at least 6 charter users run it on real machines for 2 weeks
  - task success ≥ 80% on T1–T6
  - no data leaves by default (checked against
    `80-go-to-market/trust/WHAT-LEAVES-YOUR-MACHINE.md`)

### 5.3 Return queue (ranked; evidence re-ranks it after every increment)

| Rank | Group | Specs (section level) | Comes back when |
|------|-------|-----------------------|-----------------|
| 1 | **Server attacks** | `03-agent/07-collection-modules/log-stream`, `01-frontend/10-module-detail-views/log-sources-view`, `03-agent/08-response-modules/kill-switch`, `quarantine` | ≥ 3 charter users run internet-facing servers and ask about logins or attacks |
| 2 | **What changed on my machine** | `03-agent/05-detection-modules/file-watch`, `threat-scan`, `03-agent/01-runtime/self-protection`, matching views | H1 stories involve "something was changed or installed" |
| 3 | **Developer protections** | `03-agent/06-assessment-modules/secret-scan`, `dependency-scan`, `03-agent/07-collection-modules/cron-watch` | leaked-key or supply-chain stories |
| 4 | **AI agent watcher + coding agent** | `02-backend/03-coding-runtime/*`, `01-frontend/06-terminal-and-coding-ui/*`, `02-backend/02-ai-engine` (copilot, operator, router) | H3 passes (it moves to rank 1 if it's the strongest pain) |
| 5 | **DNS and threat intel** | `03-agent/05-detection-modules/dns-watch`, `threat-intel` | users ask "is this domain bad?" |
| 6 | **Containers** | `03-agent/07-collection-modules/container-watch`, `containers-view` | ≥ 3 users run Docker on the watched servers |
| 7 | **Team buyer needs** | `03-agent/06-assessment-modules/vuln-check`, `config-check`, `compliance-mapping`, `system-map`, `compliance-view` | H9 passes; a team lead names these as must-haves |
| 8 | **Deep inspection** | `03-agent/09-traffic-and-privacy/*`, `08-feature-views/deep-inspection-consent`, `traffic-inspector-ui` | spike S7 passes and users ask what's *inside* the traffic |
| 9 | **Devices** | `03-agent/08-response-modules/usb-guard`, `03-agent/02-capture-core/device-events` | laptop users ask for USB control |
| 10 | **Cloud sources** | `03-agent/07-collection-modules/cloud-integrations`, settings | team leads ask for cloud audit in the same place |
| 11 | **ML engine** | `03-agent/11-ml-engine/*`, `ml-labeling-ui` | rules alone produce too much noise or miss things (measured) |
| 12 | **Canvas builder** | `01-frontend/07-canvas-builder/*` | users ask to automate their own flows |
| 13 | **Media pipeline** | `03-agent/10-media-pipeline/*`, `media-controls-ui` | last; only on clear demand |

Pass A fills in every remaining spec, so that each one is in exactly one
increment or one queue group. A script checks this (§7).

## 6. What gets regenerated

### 6.1 Starting documents

| Document | Change | Source of truth |
|----------|--------|-----------------|
| `README.md` | Rewritten: status, active increment, reading order, a short tree | this plan |
| `00-foundation/BUILD-PLAN.md` | New: increments, release rhythm (ship → 1 week of fixes → learn → re-rank), time boxes | §3, §5 |
| `00-foundation/agent-handoff-guide.md` | §6 rewritten for increments; the kickoff points to `prompts/build/` | PD-1, PD-3 |
| `00-foundation/definition-of-ready.md` | + "spec or behaviors belong to the active increment" | PD-3 |
| `00-foundation/decisions-log.md` | + PD-1 to PD-4; D-008 and D-014 amended (marked amended, never deleted) | §2 |
| `00-foundation/vision.md` | + a v1 focus line | D-062, wedge |
| `20-increments/*` | New: INCREMENT.md files + RETURN-QUEUE.md | §5 |
| `COVERAGE.md` | + a status column for every spec | §5 |
| Test Tracker | + an increment tag on every test, and a filter for the active increment | §5 |
| `10-discovery/*` | Renamed folder; links updated; content unchanged | — |
| `99-integration/release-checklist` | + per-increment release items: no demo code (D-057), the "what leaves" page checked, rollback tested | D-057, trust docs |

### 6.2 Prompts

| Prompt | Purpose | Inputs | Output | Gate |
|--------|---------|--------|--------|------|
| `design/claude-design-L0.md` | Build the L0 prototype for the 8 test tasks only | DEMO-BUILD §2, fixtures, design tokens | clickable prototype | Ek tests it with users |
| `design/claude-design-full.md` | The full 59-screen brief, kept as a reference | DESIGN-BRIEF | designs for later increments | used only when a queue group is pulled |
| `build/build-kickoff-increment.md` | Build agent kickoff for the active increment | INCREMENT.md, the specs and behaviors it pulls, contracts | branch + PR per spec | Ek merges |
| `build/spike-runner.md` | Run one feasibility spike | its spike row | write-up + numbers | Ek reviews |
| `discovery/interview-synthesis.md` | Turn session notes into findings | `results/*.md` | findings + hypothesis scoreboard | none |
| `discovery/prototype-round-review.md` | Decide the L0 changes after each round | round notes | change list for the next version | Ek |
| `planning/pull-next-increment.md` | Re-rank the queue and draft the next INCREMENT.md | feedback, metrics, queue | a ranked queue + draft increment | Ek approves |
| `planning/spec-refresh.md` | Rewrite pulled specs with what we've learned | specs + findings | updated specs (DoR clean) | PR review |
| `ops/T1`–`T10` | Moved from `90-operations/prompts` | — | — | as in OPS-AGENT |

## 7. Checks (extending `tools/docs/check_docs.py`)

- Every spec is in **exactly one** increment or queue group.
- Every behavior number an increment pulls exists in that spec.
- No spec in the active increment depends on a Proposed decision.
- Every prompt in `prompts/` names its inputs, outputs and gate.
- The current checks still pass: paths, behaviors vs tests, decision IDs,
  sections, fixtures.

## 8. Order of work

| Pass | What | When | Size |
|------|------|------|------|
| **A. Restructure** | Everything in §6 + the checks in §7. No spec rewritten. | after Ek approves this plan | one working session |
| **B. Discovery** | Interviews, L0 rounds, spikes (`10-discovery/VALIDATION-PLAN.md`) | weeks 1–8 | Ek's time |
| **C. Re-cut increment 1** | Apply the wedge and persona results; refresh the inc-0 and inc-1 specs (`planning/spec-refresh.md`) | at the validation gate | one session |
| **D. Wave 2 documents** | Positioning, MVP scope (= inc-1), pricing, metrics, launch kit, release and update | after the gate | one to two sessions |
| **E. Build** | Increment 0 → ship → increment 1 → ship → pull from the queue | after the gate | time-boxed per increment |

## 9. Needs Ek

1. Approve or change PD-1 to PD-4, including **amending D-014** (Accepted).
2. Weekly hours. These set the time boxes for increments 0 and 1.
3. Whether to rename `70-discovery` → `10-discovery` (links get updated
   automatically).
4. The Wave 1 inputs still open:
   - market focus
   - license
   - charter thank-you offer
   - agreeing to the pass marks
   - the demo home city
