# Changes in Pass A: increments, return queue, prompts (2026-10-01)

Pass A carried out `MASTER-PLAN.md`. **No spec text was changed**: still
152 specs, 925 behaviors with named tests, and 170 tools. What changed is
the frame around them.

## New

- **`20-increments/`**
  - `README.md`
  - `inc-0-walking-skeleton/INCREMENT.md`
  - `inc-1-see/INCREMENT.md`
  - `inc-2-stop-and-server/INCREMENT.md`
  - `RETURN-QUEUE.md`

  Every one of the 925 behaviors is placed exactly once:

  | Where | Behaviors |
  |-------|----------:|
  | Increment 0 | 83 |
  | Increment 1 | 195 |
  | Increment 2 | 121 |
  | **v1 total** | **399 (65 specs)** |
  | Return queue (14 groups) | 526 |

  Inside every increment the build order is frontend → backend → agent →
  integration.
- **`00-foundation/BUILD-PLAN.md`:** the build rulebook (order, gates,
  time boxes, who builds what, repos).
- **`prompts/`:** one folder for every prompt (D-066).
  - New: `design/claude-design-L0.md`, `design/claude-design-full.md`,
    `build/build-kickoff-increment.md`, [archived spike runner](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/prompts/build/spike-runner.md),
    `discovery/interview-synthesis.md`, `discovery/prototype-round-review.md`,
    `planning/pull-next-increment.md`, `planning/spec-refresh.md`
  - Moved: the Ops prompts, now in `prompts/ops/` (T1 to T10), each with a
    Serves/Inputs/Outputs/Gate header
- **Decisions D-063 to D-066** (Proposed):
  - increments, frontend → backend → agent inside each
  - phased scope (amends D-014)
  - spec library + increments
  - one prompts folder

## Changed

- `70-discovery/` renamed to **`10-discovery/`** so it reads first. Every
  link was updated.
- `decisions-log.md`: D-008 and D-014 carry an "Amendment proposed" note.
  They stay Accepted until Ek accepts D-063 and D-064. D-044 notes that
  D-063 makes its reading order the build order inside increments.
- `agent-handoff-guide.md`:
  - The packet is now one section's part of the active increment.
  - §6 is rewritten from "parallel sections" to "increments, frontend →
    backend → agent".
- `definition-of-ready.md`: a new **Increment** block. Specs not pulled by
  the active increment are not build-ready.
- `vision.md`: a v1 line (three increments, return queue).
- `10-discovery/DEMO-BUILD.md`: L0 uses `prompts/design/claude-design-L0.md`;
  L1 is what increment steps 1–2 produce.
- `90-operations/OPS-AGENT.md` and its README point to `prompts/ops/`. T1
  only builds what the active increment pulls; T4 and T6 report increment
  progress and the user-time vs document-time guardrail.
- `README.md` (generated) is rewritten: status, reading order, layout, a
  shorter tree.
- `COVERAGE.md` §6 (generated): where every spec's behaviors are built.
- `DECISIONS-NEEDED.md` (generated): "accept first" list for the planning
  decisions.
- `tools/docs/check_docs.py`: two new checks, plus `20-increments` and
  `prompts` in the path check.
  - every behavior is placed exactly once
  - every prompt has its header
- **Test Tracker** (artifact): every test is tagged with its increment or
  queue group, and a new filter shows Inc 0 / Inc 1 / Inc 2 / v1 / Queue.

## Deliberately not done in Pass A

- **Spec rewrites.** They happen in Pass C (`prompts/planning/spec-refresh.md`)
  after the interviews. That includes adding the per-increment release
  items to `99-integration/release-checklist`.
- **Moving spec folders.** Kept in place, so tests, the tracker and
  cross-references stay valid (D-065).
