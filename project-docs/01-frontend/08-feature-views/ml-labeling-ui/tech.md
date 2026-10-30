# Tech Spec: ML Labeling and Training View

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Canvas-mode views DATA and TRAINING.

## Target layout
- `app/src/features/views/ml/` — Label.tsx, Suggestions.tsx, Training.tsx, Models.tsx

## Proposed changes
### 1. Labeling
—

### 2. Training
—

### 3. Models
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `label_table` | component |
| 2 | `suggestions_panel` | component |
| 3 | `dataset_health` | component |
| 4 | `training_pipeline` | component |
| 5 | `footer_text` | component |
| 6 | `model_versions` | component |
| 7 | `export_stream` | component |
| 8 | `label_stats_and_cancel` | component |
| 9 | `retire_and_delete_model` | component |

## Rollout / migration
None — new code.
