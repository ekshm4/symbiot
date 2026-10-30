# Product Spec: Model Settings

**Section:** 01-frontend/05-ai-ui · **Spec:** model-settings-ui
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
Add, test and remove models; choose which model handles which job; set cloud permissions — understandable for non-coders.

## Problem
Onboarding's "Add a model" and D-012 routing need a friendly place.

## Goals
- Add provider presets (Ollama local, LM Studio, OpenAI-compatible URL, Anthropic, Google)
- Test connection
- Role assignment
- Cloud permission switches

## Non-goals
- Model downloads

## Behavior
1. Presets prefill base URLs (Ollama `http://127.0.0.1:11434/v1`, LM Studio `http://127.0.0.1:1234/v1`).
2. "Test" runs `health` + `listModels` and shows latency and model count or a plain error.
3. Each role row shows the assigned model(s) and mode; cloud models show an amber CLOUD tag.
4. Removing the last model returns AI to unavailable state without errors.

## Plain-language layer
- "Local models run on this machine — nothing leaves it. Cloud models send your question to the provider."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ai.providers` | [[provider]] | `[]` | see contract |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `Toggle`, `Button`, `ModelBadge`
- States to design: no models, testing, error, ready
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
