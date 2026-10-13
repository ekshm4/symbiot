# Release checklist

Checked by `tools/dev/check_release.py`, which is meant to FAIL until each
item is true. A checklist that passes on an empty repository is not a
checklist.

Run it:

    python3 tools/dev/check_release.py

## Blocking conditions

Release is blocked unless all three hold.

### 1. No Proposed decision that a shipped section depends on

A section may not ship while a decision it relies on is still **Proposed** in
`00-foundation/decisions-log.md`. Building on a Proposed decision means
shipping a guess about a choice the owner has not made.

    python3 ../symbiot-docs/tools/docs/check_docs.py

Current state: the event pipeline and the AI engine both list Proposed
decisions among their dependencies (D-013, D-016, D-042, D-061, D-068 and the
D-071–D-078 set). **This is Ek's call and nothing here can close it.**

### 2. The safety e2e suite passes

Four areas, because each is a hard line rather than a feature:

- **permissions** — `operator-permissions.md` §1 and §2: no AI actor reaches a
  forbidden tool under any profile or any model strategy.
- **injection** — P5: captured content never reaches a model as an
  instruction, and a plan built on flagged data is marked.
- **kill switch** — capture stops and the state the Agent reports matches the
  state it acts on.
- **redaction** — P6: nothing secret is written, and nothing secret leaves for
  a cloud model.

Current state: all four are covered by unit and component tests
(`ai_safety.rs`, `ai_runtime.rs`, `ai_adapter.rs`, `redaction_*.rs`,
`queue_behaviours.rs`). The **end-to-end** suite does not exist: no harness
drives the built App against a running Agent. See
`packaging/KNOWN-LIMITATIONS.md`.

### 3. The performance budget passes

Per-source capture limits, enrichment latency, redaction throughput and the
rules engine all have budgets asserted in tests. The CI job that fails a build
on regression does not exist yet, and the 50k events/s flood fixture needs the
VM.

## Required artefacts

| Artefact | Where | State |
|---|---|---|
| Dependency licenses + clean-room attestation | `packaging/LICENSES.md` | generated, 0 copyleft, 0 undetermined |
| Attribution for bundled data | `packaging/ATTRIBUTION.md` | present; nothing ships yet, and it says so |
| Known limitations | `packaging/KNOWN-LIMITATIONS.md` | present, 18 items |
| User docs (six) | `docs/` | present |
| Manual review pass | `packaging/MANUAL-REVIEW.md` | **a human must do this** |

## Manual review (behaviour 4)

Not automatable, and the gate reports it as outstanding until the file exists.
The pass checks, and the record states who checked and when:

- each prototype screen matches the design
- plain-language strings read at a non-expert level
- keyboard-only navigation works end to end
- dark and light both look right

## Approvals

Per `AGENTS.md`: never push to `main`, never merge, never publish. A release
is Ek's decision (D-058).
