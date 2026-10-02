# 20-increments

**How Symbiot gets built: in increments, not all at once** (D-063, D-064
and D-065, all Proposed).

The 152 specs in `01-frontend`, `02-backend`, `03-agent` and
`99-integration` are a **library**. An increment pulls specs, or numbered
behaviors of a spec, from that library and builds them as one thin slice
that works end to end. A user can install each slice.

## Active increment

**None yet.** Building starts when the validation gate passes
(`10-discovery/VALIDATION-PLAN.md` §4, D-061). Until then, only
feasibility spikes are built.

## v1 = increments 0, 1 and 2

| Increment | What a user can do | Specs | Behaviors | Time box* |
|-----------|-------------------|------:|----------:|----------|
| [0 — Walking skeleton](inc-0-walking-skeleton/INCREMENT.md) | install a package and watch programs start in the App | 20 | 83 | 2–3 weeks |
| [1 — See](inc-1-see/INCREMENT.md) | see what every program talks to; plain alerts; Explain | 49 | 215 | 6–8 weeks |
| [2 — Stop, and the server](inc-2-stop-and-server/INCREMENT.md) | block and stop safely with undo and audit; add a server | 25 | 123 | 4–6 weeks |
| **v1 total** | | **68** | **421 of 945 (45%)** | **12–17 weeks** |
| [Return queue](RETURN-QUEUE.md) | 14 ranked groups that come back on evidence | 96 | 524 | — |

\* At an assumed 15–20 hours a week with AI build agents doing most of the
coding. **NEEDS EK:** real weekly hours. Spec counts overlap, because a
spec can be started in one increment and finished in a later one.

## The order inside every increment

```mermaid
flowchart LR
  S0[Step 0: mocks and fixtures for this slice] --> F[Step 1: Frontend<br/>screens on fakes, then mock-agent]
  F --> B[Step 2: Backend<br/>App Rust side, real protocol to mock-agent]
  B --> A[Step 3: Agent<br/>symbiotd replaces mock-agent]
  A --> I[Step 4: Integration<br/>real machines, release]
  SP[Feasibility spikes for the Agent] -.run in parallel with step 1.-> A
```

- **Frontend first.** The screens are built against the contracts and
  fixtures, so they can be shown to charter users early. This is the L1
  demo level in `10-discovery/DEMO-BUILD.md`.
- **The backend** replaces the fakes with the real protocol. The App then
  runs end to end against `mock-agent`.
- **The Agent** produces the same contract for real. When it's swapped in,
  the screens don't change.
- **Integration** proves it on real machines and ships it.

## The cycle between increments

1. Ship to charter users, with release notes and a rollback path.
2. A **fix week**: fix what they hit and add no new features.
3. Learn: feedback triage (Ops Agent T5), metrics (T6), worry list (T10).
4. Re-rank the return queue (`prompts/planning/pull-next-increment.md`).
5. Refresh the pulled specs with what was learned
   (`prompts/planning/spec-refresh.md`).
6. Build the next increment (`prompts/build/build-kickoff-increment.md`).

## Rules

- A behavior belongs to **exactly one** increment or one queue group.
  `tools/docs/check_docs.py` checks this for all 945.
- A spec is build-ready only while its increment is active
  (`00-foundation/definition-of-ready.md`).
- Time boxes are fixed. If an increment doesn't fit, cut it **thinner**
  and move the rest back to the queue. Don't let it run longer.
- Until v1 ships, time spent with users each week must be at least the
  time spent on documents (`MASTER-PLAN.md` §3).
