# Product Spec: Copilot (suggests only)

**Section:** 02-backend/02-ai-engine · **Spec:** copilot
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
The AI that drafts: label suggestions, rules, privacy policies, canvas commands and plans — nothing is written or enabled until you approve.

## Problem
Prototype: "AI COPILOT — SUGGESTS ONLY · nothing is written until you approve" and "THE LLM DRAFTS — YOU APPROVE & RUN".

## Goals
- `AiService.draft` for rule/policy/plan/command/labels
- Drafts validated before display
- Suggestion-only writes

## Non-goals
- Executing anything

## Behavior
1. `draft('rule', …)` returns YAML validated with `rules.validate`; invalid drafts are retried once, then shown with the error.
2. `draft('policy', …)` returns a proxy policy validated by `privacy.preview_policy` on a sample.
3. `draft('labels', {event_ids})` calls `ml.suggest_labels` (suggestion store only).
4. `draft('command', {component})` returns a `symbiot …` command and plain reason for the canvas card.
5. `draft('plan', …)` returns a Copilot plan draft that appears in Plan View as a draft needing Adopt.
6. Copilot never calls write tools other than the suggestion tools in operator-permissions §6.

## Plain-language layer
- "AI COPILOT — SUGGESTS ONLY · nothing is written until you approve"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `rules.validate` | check rule drafts |
| `privacy.preview_policy` | check policy drafts |
| `ml.suggest_labels` | label suggestions |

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
- States to design: drafting, draft ready, draft invalid
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
