# Product Spec: Dataset Gate and Export

**Section:** 03-agent/11-ml-engine · **Spec:** dataset-gate-and-export
**Contracts:** operator-permissions@1.2.0, ml-dataset-and-model@1.0.0, module-interface@1.1.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Show dataset health, unlock training at 1,000 training-ready labels, and export the labeled dataset as JSONL for the user.

## Problem
Training on too little data gives bad models; users need to see progress and own their data.

## Goals
- Gate at 1,000
- Dataset health stats
- Streaming export

## Non-goals
- Exporting unlabeled events
- Exporting model weights

## Behavior
1. `ml.dataset_health` returns labeled total, per-label counts, training_ready count, gate status and the prototype strings.
2. Training tools refuse with `CONFLICT` and the gate text while training_ready < 1,000.
3. `ml.export_dataset` streams (via `transfer.*`) one JSONL line per training_ready event: redacted event, label, features (current features.version).
4. Exports include a header line `{"_meta": {features_version, count, created}}`.
5. Excluded events never appear in exports.

## Plain-language layer
- "Gate met — 1,240 labeled events (≥ 1,000)" / "Gate not met — 620 / 1,000 to unlock training"
- "~/.symbiot/exports/ds_20260709.jsonl · labeled + training_ready events only"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `ml.dataset_health` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `ml.export_dataset` | read | — | human, remote_human |

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
