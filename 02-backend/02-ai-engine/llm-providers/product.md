# Product Spec: LLM Providers

**Section:** 02-backend/02-ai-engine · **Spec:** llm-providers
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** D-068

> Refreshed in Pass B (2026-10-02): behavior 4 follows D-068.

## Summary
Adapters for any model: OpenAI-compatible (Ollama, LM Studio, llama.cpp, vLLM, OpenRouter, OpenAI…), Anthropic and Google, with health checks and model listing.

## Problem
Users want to use whatever model they have, local or cloud (D-012).

## Goals
- Three adapter kinds
- Streaming + tool calls
- Locality detection
- Keys in keyring
- Health + list models

## Non-goals
- Bundling a model
- Fine-tuning

## Behavior
1. Providers implement `listModels`, `health`, `chat` per the contract for kinds `openai_compatible`, `anthropic`, `google`.
2. Locality is `local` when `base_url` host is loopback or an RFC1918/ULA address, else `cloud`; the user may mark a local-network server as cloud but never a public host as local.
3. API keys are stored in the OS keyring and only referenced by `api_key_ref`.
4. Tool definitions are translated to each provider's native tool format when the model supports it; models without native tool support are marked `supports_tools: false` and are served by the model adapter's constrained, prompted or none strategy (`model-adapter`, D-068) instead of being excluded.
5. Provider errors map to the contract error codes.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- Provider registry used by model-router

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: none
- States to design: n/a
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
