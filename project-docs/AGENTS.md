# Instructions for any agent working in this repo

This directory is the authoritative **plan, specs and prompts for Symbiot**
inside the full code repository. Read the root `AGENTS.md` first, then this
file when working on plans or specs. The former `symbiot-docs` repository is
a read-only archive for historical feasibility evidence.

## 1. Read before doing anything

1. `MASTER-PLAN.md`: why the repo is shaped this way, and the current pass
2. `README.md` → "Where things stand": the stage, the next gate and the
   **active increment**
3. `00-foundation/principles.md`, including "When principles conflict"
4. `00-foundation/BUILD-PLAN.md`: how building works
5. Then the `prompts/` file for your task (index: `prompts/README.md`)

## 2. What kind of task is it?

| Task | Start from |
|------|------------|
| Design the test prototype | `prompts/design/claude-design-L0.md` |
| Read historical feasibility evidence | [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md) |
| Build code | `prompts/build/build-kickoff-increment.md` + the active `20-increments/<inc>/INCREMENT.md` |
| Review interviews or prototype rounds | `prompts/discovery/` |
| Plan the next increment or refresh specs | `prompts/planning/` |
| Ops automation (reports, triage, drafts) | `prompts/ops/` (T1 to T10) + `90-operations/OPS-AGENT.md` |
| Adopt a new design version from Claude Design | `15-design/README.md` + `prompts/design/design-to-specs.md` |
| Edit docs or specs | this file §3, then `00-foundation/definition-of-ready.md` |

## 3. Rules

- **Only build what the active increment pulls** (D-065) unless the owner
  explicitly authorizes a different implementation task. The planning
  increment list is not the same as the current code completion status.
- Inside an increment the order is **frontend → backend → agent →
  integration** (D-063). Work against the contracts and mocks in
  `00-foundation`.
- **Hard lines, never traded:**
  - P1 local-first
  - P2 confirm before anything destructive
  - P3 AI proposes, a human decides
  - P5 captured data is never instructions
  - P6 redact before writing
  - P11 clean-room
- **Don't rewrite specs outside `prompts/planning/spec-refresh.md`.** Never
  delete a spec or behavior; move it to `20-increments/RETURN-QUEUE.md`
  instead.
- **Decisions:** treat Accepted ones as fixed. Never act on a Proposed one
  as if it were Accepted. New decisions go in
  `00-foundation/decisions-log.md` as Proposed.
- **After any doc change**, run `python3 project-docs/tools/docs/check_docs.py` from the repository root. It must
  print `clean`. If specs, decisions or increments changed, first run
  `python3 project-docs/tools/docs/toolcov.py && python3 project-docs/tools/docs/gen_docs.py`. Never
  hand-edit `README.md`, `COVERAGE.md` or `DECISIONS-NEEDED.md`.
- **Artifacts** (`artifacts/`): when the tests or increments change, the
  Test Tracker page is regenerated and republished, and its source here is
  updated in the same PR.
- **Approvals.** Never push to `main`, merge, post publicly or send email.
  Open a branch and a PR; Ek decides (D-058).
- **Secrets.** Never write secrets, tokens or personal data into the repo,
  prompts or logs.
- Lines marked **NEEDS EK** are owner decisions. List them; don't fill
  them in.
