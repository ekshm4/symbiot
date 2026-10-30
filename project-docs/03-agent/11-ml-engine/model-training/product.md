# Product Spec: Model Training

**Section:** 03-agent/11-ml-engine · **Spec:** model-training
**Contracts:** operator-permissions@1.2.0, ml-dataset-and-model@1.0.0, module-interface@1.1.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Train an isolation-forest model locally on the user's labels, with progress, at low priority, producing a new inactive model version.

## Problem
Detection should adapt to each machine without sending data anywhere ("weights never leave this machine").

## Goals
- Own isolation forest (200 trees, sample 256)
- Threshold from labeled data
- Progress events
- Cancelable

## Non-goals
- Deep learning models
- GPU training
- Automatic retraining

## Behavior
1. `ml.train {trees=200, sample_size=256}` starts a background job (only one at a time) at nice 19 and returns a job id; a second call returns `CONFLICT`.
2. Training uses events labeled normal (fit set); suspicious/anomaly labels are held out to choose the threshold that maximizes F1 on labeled data, clamped to [−0.8, −0.3].
3. Progress events report percent every 5% ("% — fitting 200 trees") and completion ("done in 41 s · saved as v4").
4. The result is saved as the next tag `v<N>` with metadata per contract, status `inactive`.
5. `ml.cancel_training` stops the job within 2 s and saves nothing.
6. Training is deterministic for a given dataset and seed.

## Plain-language layer
- "TRAINING… 62% — fitting 200 trees"
- "done in 41 s · saved as v4 · produces a new versioned model — nothing auto-activates"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `ml.train` | write | yes (new inactive model) | human, remote_human, operator |
| `ml.cancel_training` | write | yes | human, remote_human, operator |
| `ml.training_status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `ml/info` | training progress/completion |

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
