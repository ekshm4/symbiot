# Product Spec: Natural-Language Routing

**Section:** 01-frontend/06-terminal-and-coding-ui · **Spec:** natural-language-routing
**Contracts:** app-feature-interface@1.0.0, terminal-protocol@1.0.0, workspace-schema@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0
**Decisions:** —

## Summary
In the terminal input, commands run in the shell and plain English goes to the AI — automatically, with `!` and `#` to force either way.

## Problem
Prototype: "PLAIN ENGLISH AUTO-ROUTES TO AGENT"; non-coders should be able to type what they want.

## Goals
- Local classifier
- Overrides `!` and `#`
- Visible routing hint
- No model needed for classification

## Non-goals
- Translating English into shell commands silently (AI proposes, user runs)

## Behavior
1. Input whose first token is an executable on `$PATH`, a shell builtin, an alias, or a path, or which contains shell syntax (`|`, `>`, `&&`, `$(`), routes to the shell.
2. Other input routes to the AI (Operator for system tasks, Coding Agent when a workspace is open); a hint shows "→ AI" or "→ shell" before Enter.
3. A leading `!` forces shell; a leading `#` forces AI.
4. When AI is unavailable, English input shows the no-model empty state and nothing is run.
5. Classification is local and takes < 5 ms.

## Plain-language layer
- "PLAIN ENGLISH AUTO-ROUTES TO AGENT"
- Hint chips: "→ shell" / "→ AI"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `AiService` | route English |
| `TerminalService` | run commands |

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
- Components: `TerminalInput`
- States to design: shell, AI, AI unavailable
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
