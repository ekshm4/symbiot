# Product Spec: Rules View

**Section:** 01-frontend/08-feature-views · **Spec:** rules-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0, ml-dataset-and-model@1.0.0, rule-format@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
The canvas RULES mode: list, test, write and enable rules — detection rules and pre-label candidates in one place — with Copilot drafting and validation.

## Problem
Prototype: "RULES — PRE-LABEL CANDIDATES FOR YOUR REVIEW (NEVER AUTO-COMMIT)" plus detection rules from modules.

## Goals
- List with filters (mode, source)
- Rule editor with validation
- Test against recent events
- Enable/disable
- Copilot drafts

## Non-goals
- Editing built-in rules (clone instead)

## Behavior
1. Rules list shows name, rule summary (e.g. `network_dest regex :(4242|31337)$`), mode chip, match count and enabled state.
2. "+ NEW RULE — match on process, command, summary or network destination" opens a form that generates rule-format YAML, with a YAML tab for Pro.
3. Validate shows errors with line numbers from `rules.validate`.
4. Test runs `rules.test` and shows matching recent events.
5. Built-in rules are read-only with a Clone button.
6. Save and enable go through ActionUI; AI-drafted rules arrive disabled.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `rules.list / get / validate / test` | read |
| `rules.save / set_enabled / delete` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `AiService` | draft('rule') |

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
- Components: `DataTable`, `Button`, `Panel`
- States to design: invalid, disabled, enabled, built-in
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
