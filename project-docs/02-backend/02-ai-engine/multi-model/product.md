# Product Spec: Multi-Model Modes

**Section:** 02-backend/02-ai-engine · **Spec:** multi-model
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
Use several models at once: fallback when one fails, compare answers side by side, and have a second model review a plan before you see the confirm dialog.

## Problem
D-012: more than one model at a time, for reliability and a second opinion.

## Goals
- fallback
- parallel_compare
- plan_review

## Non-goals
- Automatic voting/ensembles that pick silently

## Behavior
1. `fallback` tries models in order on error or 60 s timeout and labels which model answered.
2. `parallel_compare` sends the same request to all route models and shows answers side by side; the user picks one to continue.
3. `plan_review` sends the Operator's plan to the reviewer model with the plan and its evidence; the review (agree/concerns) is attached to the plan shown in Plan View.
4. A cloud model is never used as fallback for a role with `allow_cloud: false`.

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
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `ModelBadge`
- States to design: comparing, fallback used, review concerns
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
