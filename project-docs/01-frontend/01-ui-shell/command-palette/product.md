# Product Spec: Command Palette

**Section:** 01-frontend/01-ui-shell · **Spec:** command-palette
**Contracts:** app-feature-interface@1.0.0, config-schema@1.0.0
**Decisions:** —

## Summary
A Warp-style palette (Ctrl+K) that searches and runs every command and every Agent tool, and accepts plain-English requests that go to the AI.

## Problem
P4 requires every action to be reachable; a palette makes that true and fast for keyboard users.

## Goals
- Fuzzy search commands
- Agent tools listed with plain titles
- Arguments form for tools
- Plain-English fallback to AI
- Recent commands

## Non-goals
- Custom user macros (later)

## Behavior
1. `Ctrl+K` opens the palette; `Esc` closes; focus returns to the previous element.
2. Search matches command titles, keywords and tool titles/descriptions with fuzzy ranking; results appear within 30 ms for 500 items.
3. Selecting a read tool runs it and shows the result in a panel; selecting a write/destructive tool opens an argument form, then submits through `ActionUI.proposeTool` (never executes directly).
4. Tool argument forms are generated from the tool's JSON Schema (string, number, boolean, enum, arrays of strings).
5. If no result matches and AI is available, the last row offers "Ask Symbiot: <text>", which opens the AI panel with the text (operator role).
6. The 8 most recent commands appear when the query is empty.
7. `CommandRegistry.register` from features adds commands immediately.

## Plain-language layer
- Placeholder: "Search actions, tools, views — or just say what you want"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `tools.list` | list tools for the active Agent |

## Services used
| Service | Use |
|---|---|
| `CommandRegistry` | implements |
| `AgentDirectory` | tools of active Agent |
| `ActionUI` | propose write tools |
| `AiService` | plain-English fallback |

## Provides to other sections
- `CommandRegistry` service

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `CommandPalette`, `Button`
- States to design: empty query (recents), no results, AI unavailable (no fallback row), loading tools
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
