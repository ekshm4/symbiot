# Build Plan

**Status:** Proposed (D-063, D-064, D-065) · 2026-10-01

This is the rulebook for building. **What** to build is in `20-increments/`.
**Why** this approach was chosen is in `MASTER-PLAN.md`.

## 1. The model

| Before | Now |
|--------|-----|
| All 28 sections built in parallel, wired together at the end | Thin slices built end to end, one increment at a time |
| Every prototype feature in v1 (D-014) | v1 = increments 0–2 (65 specs, 399 behaviors); the rest returns on evidence (D-064) |
| Section = unit of work | **Increment step × section** = unit of work (D-065) |
| Users meet the product at the end | Charter users install every increment from increment 1 on |

## 2. Order

**Across increments:** increment 0 (walking skeleton) → 1 (See) → 2 (Stop,
and the server) = v1. After that, the next increment comes from the top of
`20-increments/RETURN-QUEUE.md`, once its trigger is met.

**Inside an increment:** step 0 mocks and fixtures → step 1 **frontend** →
step 2 **backend** → step 3 **agent** → step 4 **integration**.

**Why frontend first works here:**

- The contracts (`app-agent-protocol`, `tool-api`, event and alert
  schemas) and `mock-agent` already define exactly what the Agent will
  send.
- Screens built against them can be shown to charter users weeks before
  the Agent is real.
- When the real Agent arrives it speaks the same contract, so the screens
  don't change.
- The risk of this order is that the UI looks done before the Agent is
  proven. Two things answer it:
  - feasibility spikes run during step 1
  - an increment counts as done only after step 4, on real machines

## 3. Gates

| Gate | Passes when | Blocks |
|------|-------------|--------|
| Validation gate | `10-discovery/VALIDATION-PLAN.md` §4 | increment 0 |
| Spike gate | S1, S2 and S10 pass (S3 for increment 1) | increment 0's agent step (increment 1's for S3) |
| Step gate | the previous step's contract-facing tests pass | the next step |
| Increment done | its "Done when" list, on real machines | shipping |
| Release | release checklist items for the slice; no demo code (D-057); "what leaves" page still true | charter-user install |
| Fix week over | no open "blocker" issues from charter users | pulling the next increment |

## 4. Time boxes and scope

- Every increment has a fixed time box (`20-increments/README.md`). If it
  won't fit, **cut the increment thinner**: move behaviors back to the
  return queue. The time box doesn't stretch.
- A behavior moved back keeps its spec and named test. Only its place in
  the plan changes.
- **NEEDS EK:** weekly hours. They set every time box.

## 5. Who builds what

- **Build agents** (Claude Code or similar) get one increment step for one
  section: `prompts/build/build-kickoff-increment.md`. They open a PR per
  spec. Ek reviews and merges.
- **Spikes:** [archived spike runner](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/prompts/build/spike-runner.md).
- **Ek** owns the gates, merges, charter contact and the queue ranking.
- **The Ops Agent** keeps the docs consistent and reports progress
  (`90-operations/OPS-AGENT.md`).

## 6. Repos

- **`symbiot-docs`** (this repo): specs, plans and prompts.
- **The code repo** (**NEEDS EK:** name, and whether code already exists)
  holds the Tauri v2 App and the Rust Agent (D-003).
- Layout inside the code repo follows each section's `SECTION.md` "Owns"
  paths. Increment 0 creates the skeleton of that layout.
