# Product Spec: Model Versions

**Section:** 03-agent/11-ml-engine · **Spec:** model-versions
**Contracts:** operator-permissions@1.2.0, ml-dataset-and-model@1.0.0, module-interface@1.1.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
List models, activate one (confirmed), retire or delete old ones — and never activate anything automatically.

## Problem
The prototype's MODEL VERSIONS list with badges; users must stay in control of what judges their machine.

## Goals
- List with metrics
- Activate via confirmed plan
- Retire/delete
- Exactly one active model

## Non-goals
- Exporting weights
- Remote model sharing

## Behavior
1. `ml.list_models` returns tag, date, size, metrics, status badge (`ACTIVE`, `NEW`, `RETIRED`).
2. `ml.activate_model {tag}` is category `model_change` and therefore requires confirmation under default profiles; on success the previous active model becomes `inactive`.
3. At most one model is active; scoring switches atomically between events.
4. `ml.delete_model {tag}` is destructive and refused for the active model.
5. With no active model, anomaly scoring is off and status says so.

## Plain-language layer
- "MODEL VERSIONS · v4 · jul 09 · NEW · 1.2 MB · anomaly rate 3.1%"
- "Use model v4 to judge activity on this machine? You can switch back anytime."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `ml.list_models` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `ml.activate_model` | write | yes | human, remote_human, operator |
| `ml.retire_model` | write | yes | human, remote_human, operator |
| `ml.delete_model` | destructive | no | human, remote_human |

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
