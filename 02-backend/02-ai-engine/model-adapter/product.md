# Product Spec: Model Adapter

**Section:** 02-backend/02-ai-engine · **Spec:** model-adapter
**Contracts:** llm-provider-interface@1.1.0, operator-permissions@1.3.0, tool-schema@1.0.0, tool-api@1.1.0
**Decisions:** D-068 (Proposed), D-013, D-022

> New in Pass B (2026-10-02): the agent adapts to the model, not the other way round.

## Summary
Make every AI feature work with whatever model the user has, including small local models (1–3B) that have no native tool calling and can't reliably format answers. The App measures what each model can do, then drives it the way it can follow: native tools, schema-constrained JSON, a simple text protocol, or no tools at all. The App, not the model, builds every card, table and plan the user sees.

## Problem
Small local models are the private default (P1), but many of them have no tool-calling template and produce loose or broken JSON. The earlier design marked such models `supports_tools: false` and excluded them, which makes AI useless on exactly the machines Symbiot is for. The model shouldn't have to fit the agent; the agent has to fit the model.

## Goals
- Every configured model gets a usable tool strategy
- Small models get fewer, simpler tools and shorter prompts
- Broken output is repaired or degraded gracefully, never executed
- What the user sees is rendered by the App from validated data
- Each model is scored on Symbiot's own tasks before it gets a role

## Non-goals
- Fine-tuning or downloading models
- Changing tool permissions (operator-permissions stays the only source)

## Behavior
1. Adding a model runs a probe (≤ 30 s) that records a `ModelProfile`: native tool calling yes/no, structured output (`json_schema`, `json` or `none`), context window and tokens per second. Each value can be overridden in settings.
2. The runtime picks a tool strategy per model from its profile: `native` (the provider's tool API), `constrained` (one call per turn as `{"tool","args"}` under a JSON-schema or grammar-constrained decode), `prompted` (a fenced JSON block in plain text, parsed tolerantly) or `none` (the App runs the needed read tools itself and asks the model only for wording).
3. Small-model mode: when the profile's context is ≤ 8k tokens or the strategy isn't `native`, at most 5 tools are offered per turn. The App picks them from the current screen, the context chips and a keyword intent match, and offers flattened schemas with enums and one-line descriptions.
4. Every tool call is validated against the tool's JSON Schema before dispatch. An invalid call gets one repair attempt that includes the validator's error, then the runtime drops to the next lower strategy. Unvalidated arguments are never executed.
5. Answers use an `AnswerEnvelope` (`answer` as plain sentences, `evidence_refs`, optional `plan_draft`, `confidence`), decoded with the same strategy. If no valid envelope arrives, the App shows the model's text as plain text and builds the evidence from the tool results itself.
6. Presentation belongs to the App: evidence cards, tables, links and plan cards are rendered from tool results and validated envelope fields. Model output is never rendered as HTML or markdown.
7. Prompts are fitted to the model's context: tool results are summarized or truncated by the App with explicit "[truncated]" markers, keeping at least 25% of the window free for the answer.
8. For the 20 most common alert types, Explain has a deterministic plain-language template, so it gives a correct answer with a weak model or with no model at all (D-013). The model may only rephrase it.
9. `symbiot-ai eval <model>` runs a fixture suite (tool choice, argument validity, envelope validity, plain-language score, latency) and stores a score per role. The router doesn't assign a role to a model below that role's threshold, and settings shows why in plain words.
10. The strategy never widens access: roles, allowed tools and the PLAN → CONFIRM → EXECUTE rules are the same for every strategy (operator-permissions), and every run records its strategy in `ai.record`.

## Plain-language layer
- Settings, per model: "Works with Symbiot: Good for explanations · Not suitable for plans (score 41/100)."
- When degraded: "This model can't call tools reliably, so Symbiot gathered the facts and the model only wrote the summary."

## Technical layer (Pro view)
Pro shows the profile, the strategy, the tools offered per turn, repair attempts and the eval scores per role.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `tools.list` | build the per-turn tool subset and schemas |
| `ai.record` | record strategy, repairs and token counts |

## Services used
- `LlmProvider` adapters (`llm-providers`), `ModelRouter` (`model-router`), `PromptInjectionDefense` (`prompt-injection-defense`)

## Provides to other sections
- `ModelAdapter.run(role, messages, context)` used by `ai-runtime`, `explain-this`, `copilot` and `assistant-panel`
- `ModelProfile` and eval scores to `01-frontend/05-ai-ui/model-settings-ui`

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ai.models.<id>.strategy` | enum auto/native/constrained/prompted/none | `auto` | — |
| `ai.small_model.max_tools` | int | `5` | 1–12 |
| `ai.eval.thresholds.<role>` | int | explain 50, copilot 60, operator 75 | 0–100 |

## Performance budget
Probe ≤ 30 s once per model. Adapter overhead ≤ 20 ms per turn, excluding the model.

## Security and privacy notes
P3 and P5: validation before dispatch; model text escaped; captured content stays in data blocks. P6: the privacy guard runs before any cloud request, whatever the strategy.

## Design references
- `01-frontend/05-ai-ui/model-settings-ui` shows profile and scores
- `01-frontend/05-ai-ui/assistant-panel` renders `AnswerEnvelope`

## Open questions
None.
