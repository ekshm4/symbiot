# Product Spec: Model Router

**Section:** 02-backend/02-ai-engine · **Spec:** model-router
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
Decide which model does which job (explain, copilot, operator, coding, summarize, label suggestions, plan review), honoring per-role cloud permission.

## Problem
Different jobs suit different models; privacy rules differ per job.

## Goals
- Routes per role
- Defaults when one model exists
- `allow_cloud` per role

## Non-goals
- Cost optimization

## Behavior
1. With exactly one model configured, all roles route to it (cloud roles only if its locality allows under each role's `allow_cloud`).
2. A role with no allowed model makes `AiService.available(role)` false.
3. `allow_cloud` defaults to false for every role; enabling it shows a one-time explanation of what data would leave.
4. Routes are stored in `app.toml` `[[ai.routes]]`.

## Plain-language layer
- None.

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
| `ai.routes` | [[route]] | `(derived)` | see contract |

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
