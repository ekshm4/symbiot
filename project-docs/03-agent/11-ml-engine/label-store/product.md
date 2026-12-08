# Product Spec: Label Store

**Section:** 03-agent/11-ml-engine · **Spec:** label-store
**Contracts:** operator-permissions@1.2.0, ml-dataset-and-model@1.0.0, module-interface@1.1.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Store human training labels on events and keep label suggestions (from rules and Copilot) separate, so only a human click commits a label.

## Problem
The prototype's REVIEW & LABEL panel: "your click commits", "AI COPILOT — SUGGESTS ONLY".

## Goals
- Human labels via EventStore
- Suggestion store (rule candidates + Copilot suggestions)
- Stats by label

## Non-goals
- Auto-labeling
- Labeling non-event objects

## Behavior
1. `ml.set_label {event_ids, label}` from actor human/remote_human writes `symbiot.labels.training` on each event (max 500 per call); AI actors get `DENIED_BY_ACTOR`.
2. Label-candidate matches from the rules engine and `ml.suggest_labels` calls from Copilot are stored as suggestions `{event_id, label, source, reason}` and never change the event.
3. `ml.accept_suggestions {ids}` (human only) converts suggestions into labels with source `accepted_suggestion`.
4. Marking an ML alert as false positive labels its primary event `normal` with source `false_positive_mark`.
5. `ml.label_stats` returns counts per label and `training_ready` total.
6. Labels can be changed; the latest wins and all changes are audited.

## Plain-language layer
- "REVIEW & LABEL — YOUR CLICK COMMITS"
- "AI COPILOT — SUGGESTS ONLY · nothing is written until you approve"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `ml.set_label` | write | yes | human, remote_human |
| `ml.suggest_labels` | write (suggestions only) | yes | copilot, operator, coding_agent, human |
| `ml.list_suggestions` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `ml.accept_suggestions` | write | yes | human, remote_human |
| `ml.label_stats` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
`ml.suggest_labels` writes only to the suggestion store; it is the Copilot suggestion tool listed in operator-permissions §6.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
