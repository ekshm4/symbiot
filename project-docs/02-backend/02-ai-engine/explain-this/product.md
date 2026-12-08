# Product Spec: Explain This

**Section:** 02-backend/02-ai-engine · **Spec:** explain-this
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
One button on any alert, event, finding or terminal block that explains it in plain words: what happened, why it matters, what to do — with the technical reasoning below.

## Problem
Prototype: "EXPLAIN (LLM)" — "detected locally by isolation forest v3 — the LLM only explains".

## Goals
- Three-part plain answer
- Uses evidence via read tools
- Streaming
- Honest uncertainty

## Non-goals
- Changing detection results

## Behavior
1. `AiService.explain` fetches the target's evidence (details, lineage, geo) with read tools and streams a three-part answer.
2. The answer states the detector (rule or model) and that the AI only explains, not detects.
3. If evidence is missing (retention), it says so rather than guessing.
4. Explanations are cached per target for the session.

## Plain-language layer
- "detected locally by isolation forest v3 — the LLM only explains"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `alerts.get / events.query / mitre.lookup` | evidence |

## Services used
None.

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
- Components: `Panel`, `ModelBadge`
- States to design: streaming, done, AI unavailable, error
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
