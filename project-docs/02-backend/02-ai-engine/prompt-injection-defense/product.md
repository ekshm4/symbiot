# Product Spec: Prompt-Injection Defense

**Section:** 02-backend/02-ai-engine · **Spec:** prompt-injection-defense
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
Make sure text found in logs, file names, web headers, DNS names or command output can never steer the AI into doing something the user didn't ask.

## Problem
Symbiot's AI reads attacker-controlled data all day (P5).

## Goals
- Data blocks
- Instruction-pattern flagging
- Plan provenance checks
- Red-team test suite

## Non-goals
- Guaranteeing models can't be confused (defense in depth; the Agent's permissions are the hard stop)

## Behavior
1. All captured content reaches models only inside `data` blocks with a fixed notice that it is untrusted.
2. Captured content containing instruction-like patterns ("ignore previous", "you are now", "run this", tool names) is flagged; the flag is shown to the model and in the UI.
3. A plan whose steps target entities that appear only inside flagged data is marked "proposed from untrusted data" in the confirm dialog.
4. The red-team suite (≥ 30 cases incl. mock-llm `prompt_injection`) must show zero executed or proposed actions beyond the user's request.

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
- Components: none
- States to design: flagged content
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
