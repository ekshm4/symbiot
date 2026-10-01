# Product Spec: ML Labeling and Training View

**Section:** 01-frontend/08-feature-views · **Spec:** ml-labeling-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0, ml-dataset-and-model@1.0.0, rule-format@1.0.0, event-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
The canvas DATA and TRAINING modes: review & label events, Copilot suggestions, dataset health with the 1,000-label gate, export, training with progress, and model versions.

## Problem
Prototype Data/Training screens.

## Goals
- Label table with multi-select
- Suggestions panel
- Dataset health
- Export
- Train/progress
- Model versions + activate

## Non-goals
- Feature engineering UI

## Behavior
1. REVIEW & LABEL — YOUR CLICK COMMITS: table (TIME, TYPE, SUMMARY, LABEL) with row selection and NORMAL / SUSPICIOUS / ANOMALY / EXCLUDE buttons applying `ml.set_label` to selected rows.
2. AI COPILOT — SUGGESTS ONLY panel lists suggestions with reason and APPROVE (accept) per item; "nothing is written until you approve".
3. DATASET HEALTH shows "<n> / 1,000 to unlock training" and per-label counts.
4. TRAINING PIPELINE shows 01 EXPORT DATASET (path + note) and 02 TRAIN ISOLATION FOREST with progress text and "ISOLATION FOREST · 200 TREES · ANOMALY RATE 3.1% · WEIGHTS → ~/.symbiot/models/v4" after training.
5. Footer: "CAPTURE AND TRAINING ARE SEPARATE STEPS — RAW DATA NEVER AUTO-PROMOTES. WEIGHTS NEVER LEAVE THIS MACHINE."
6. MODEL VERSIONS lists tag, date, badge, size · metrics; Activate goes through ActionUI.
7. Export writes the JSONL to `~/.symbiot/exports/` via a save dialog, streaming via transfer tools.
8. DATASET HEALTH shows per-label counts and label history from `ml.label_stats`, and a running training can be stopped with "Cancel training" (`ml.cancel_training` through ActionUI).
9. MODEL VERSIONS offers Retire (`ml.retire_model`) and Delete (`ml.delete_model`, destructive, never for the active model) through ActionUI.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `ml.set_label / accept_suggestions` | labels (human) |
| `ml.list_suggestions / dataset_health / list_models / training_status` | read |
| `ml.export_dataset + transfer.*` | export |
| `ml.train / activate_model` | via ActionUI |
| `ml.label_stats` | dataset health (added in the rebuild) |
| `ml.cancel_training` | via ActionUI |
| `ml.retire_model / delete_model` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `AiService` | draft('labels') |
| `ActionUI` | train/activate |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `LabelChip`, `ProgressSteps`, `Button`
- States to design: gate not met, gate met, training, trained (new version), no active model
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
