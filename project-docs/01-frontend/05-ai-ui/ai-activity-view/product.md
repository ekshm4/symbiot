# Product Spec: AI Activity View

**Section:** 01-frontend/05-ai-ui · **Spec:** ai-activity-view
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
A live list of what every AI role is doing and has done: role, model, local/cloud, tools used, plans proposed, and results.

## Problem
Agentic control must be visible (P9).

## Goals
- Live list
- Filters
- Links to plans and audit

## Non-goals
- Prompt text by default (only if ai.audit_prompts)

## Behavior
1. Each AI run appears live with role, model, locality, start time, tools used and outcome.
2. Proposed plans link to Plan View; completed actions link to the audit viewer.
3. Filters by role, model and locality.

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
- Components: `DataTable`, `ModelBadge`
- States to design: empty, live
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
