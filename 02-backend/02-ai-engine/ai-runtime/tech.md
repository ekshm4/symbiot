# Tech Spec: AI Runtime

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Loop in Rust (`app/src-tauri/src/ai/runtime.rs`) so keys and raw provider traffic stay out of the webview (D-042); TS `AiService` facade streams events.

## Target layout
- `app/src-tauri/src/ai/runtime.rs` — loop
- `app/src-tauri/src/ai/prompts/` — role prompts (versioned .md)
- `app/src/features/ai/AiService.ts` — facade

## Proposed changes
### 1. Loop
—

### 2. Tool filtering
—

### 3. Write→plan conversion
—

### 4. Facade + streaming
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `tools_filtered_by_role` | component |
| 2 | `writes_become_plans` | component |
| 3 | `loop_limits` | component |
| 4 | `data_blocks` | component |
| 5 | `activity_recorded` | component |
| 6 | `cancel_fast` | component |
| 7 | `versioned_prompts` | unit |

## Rollout / migration
None — new code.
