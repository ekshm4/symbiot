# Tech Spec: Assistant Panel

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
A FeatureModule that registers a right-drawer view, a global shortcut and a palette provider. All model work happens in `02-backend/02-ai-engine` through `AiService.ask`; this spec renders the `AnswerEnvelope` defined in `llm-provider-interface` §6.

## Target layout
- `app/src/features/ai/assistant/AssistantPanel.tsx` — drawer, tabs with Needs you
- `app/src/features/ai/assistant/ContextChips.tsx` — context attach/remove
- `app/src/features/ai/assistant/AnswerView.tsx` — escaped text + evidence card + plan card
- `app/src/features/ai/assistant/suggestions.ts` — per-screen suggested questions
- `app/src/features/ai/assistant/register.ts` — shortcut, palette provider, `Assistant.open`

## Proposed changes
### 1. Drawer and entry points
Register the view, `Ctrl+J`, the palette provider and `Assistant.open({context})`.

### 2. Rendering
Render only validated envelope fields; evidence rows come from tool results, never from model text.

### 3. States
Empty, streaming, cancel, error, offline, no model, cloud badge.

## Data and contracts
Uses `AnswerEnvelope` and `ModelProfile` from `llm-provider-interface` 1.1.0 (§6). Adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `opens_from_every_entry_point` | e2e |
| 2 | `context_chips_attach_and_remove` | component |
| 3 | `role_and_model_badges` | component |
| 4 | `evidence_rendered_by_app_text_escaped` | component |
| 5 | `plan_card_review_only` | component |
| 6 | `flagged_data_note` | component |
| 7 | `suggested_questions_per_screen` | component |
| 8 | `no_model_state_isolated` | component |
| 9 | `stream_cancel_error_offline` | component |
| 10 | `helpful_vote_local_only` | component |

## Rollout / migration
None — new code.
