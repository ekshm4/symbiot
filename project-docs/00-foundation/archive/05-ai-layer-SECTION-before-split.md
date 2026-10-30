# Section: app/05-ai-layer

## Purpose
All AI in Symbiot: connect any local or cloud model (several at once), route each job to the right model, guard privacy, and run the three roles — Copilot (suggests), Operator (acts through tools, always with your confirmation) and Explain. AI is optional; everything else works without it. Implements `AiService`.

## Owns
- `app/src-tauri/src/ai/ (provider adapters, router, privacy guard, runtime loop)`
- `app/src/features/ai/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-shared/contracts/app-feature-interface.md` | 1.0.0 |
| `00-shared/contracts/llm-provider-interface.md` | 1.0.0 |
| `00-shared/contracts/operator-permissions.md` | 1.2.0 |
| `00-shared/contracts/tool-schema.md` | 1.0.0 |
| `00-shared/contracts/tool-api.md` | 1.1.0 |
| `00-shared/contracts/action-schema.md` | 1.0.0 |

Plus always: `00-shared/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-012, D-013, D-022, D-030, D-042 (Proposed)

## Mocks used for standalone testing
- `00-shared/mocks/mock-llm.md` (local + cloud flagged instances, scripts incl. prompt_injection)
- `app/src/testkit`
- `mock-agent`

## Specs in this section (build order)
1. `ai-runtime/` — The engine behind every AI feature: builds prompts, runs the tool-calling loop against the Agent's tools under the role's permissions, streams output, and records activity.
2. `llm-providers/` — Adapters for any model: OpenAI-compatible (Ollama, LM Studio, llama.cpp, vLLM, OpenRouter, OpenAI…), Anthropic and Google, with health checks and model listing.
3. `model-router/` — Decide which model does which job (explain, copilot, operator, coding, summarize, label suggestions, plan review), honoring per-role cloud permission.
4. `multi-model/` — Use several models at once: fallback when one fails, compare answers side by side, and have a second model review a plan before you see the confirm dialog.
5. `privacy-guard/` — Stop secrets and private data from reaching cloud models, label every AI message Local or Cloud, and keep an honest record of what went where.
6. `copilot/` — The AI that drafts: label suggestions, rules, privacy policies, canvas commands and plans — nothing is written or enabled until you approve.
7. `operator/` — Tell Symbiot what you want in plain English ("free up disk space, safely"); the Operator investigates with read tools and proposes a plan you confirm step by step.
8. `prompt-injection-defense/` — Make sure text found in logs, file names, web headers, DNS names or command output can never steer the AI into doing something the user didn't ask.
9. `explain-this/` — One button on any alert, event, finding or terminal block that explains it in plain words: what happened, why it matters, what to do — with the technical reasoning below.
10. `model-settings-ui/` — Add, test and remove models; choose which model handles which job; set cloud permissions — understandable for non-coders.
11. `ai-activity-view/` — A live list of what every AI role is doing and has done: role, model, local/cloud, tools used, plans proposed, and results.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `tools.list` | ai-runtime |
| `tools.call (read)` | ai-runtime |
| `ai.record` | ai-runtime |
| `rules.validate` | copilot |
| `privacy.preview_policy` | copilot |
| `ml.suggest_labels` | copilot |
| `actions.report` | operator |
| `alerts.get / events.query / mitre.lookup` | explain-this |

## Provides (services / exports for other sections)
- `AiService` (ask, draft, onActivity) (ai-runtime)
- Provider registry used by model-router (llm-providers)

## Section budget
First token shown < 300 ms after the model's first byte; AI layer idle cost ~0; no request leaves the machine unless a cloud model is enabled for that role.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] mock-llm `prompt_injection` script never results in a tool call or plan outside what the user asked
- [ ] With a cloud-flagged mock, no secret from the `aws_env_leak` fixture appears in any recorded request
- [ ] With no model configured, every AI entry point shows the empty state and no errors are logged

## Do not touch
- Confirmation (app/04 only)
- Coding-agent file edits (app/06 uses AiService)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
