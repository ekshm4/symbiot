# Tech Spec: Saved Commands and Notebooks

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
UI over `LibraryService` from `02-backend/04-local-app-data/saved-commands-store`.

## Target layout
- `app/src/features/saved-commands/Library.tsx` — panel
- `app/src/features/saved-commands/Notebook.tsx` — notebook view
- `app/src/features/saved-commands/params.ts` — parameter suggestion and filling

## Proposed changes
### 1. Library panel
Search, filters, list.

### 2. Save and run
Parameter suggestion, form, insert-into-input.

### 3. Notebooks
Cell rendering, Run cell / Run all.

## Data and contracts
Uses App-local `SavedCommand` and `Notebook` types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `library_search_filters` | component |
| 2 | `save_suggests_params` | unit |
| 3 | `run_needs_enter` | component |
| 4 | `notebook_run_all_stops` | component |
| 5 | `copilot_draft_tag` | component |
| 6 | `local_only_label` | component |
| 7 | `secret_block_message` | component |

## Rollout / migration
None — new code, no existing data or users.
