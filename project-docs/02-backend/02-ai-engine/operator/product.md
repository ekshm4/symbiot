# Product Spec: Operator (acts through tools)

**Section:** 02-backend/02-ai-engine · **Spec:** operator
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** —

## Summary
Tell Symbiot what you want in plain English ("free up disk space, safely"); the Operator investigates with read tools and proposes a plan you confirm step by step.

## Problem
Prototype: "AGENT · plain english → plan → your confirm" — agentic control without giving up consent.

## Goals
- Chat panel
- Investigate with read tools
- Propose plans via ActionUI
- Explain results after execution

## Non-goals
- Confirming its own steps
- Remote operator unless enabled on that Agent (D-018)

## Behavior
1. The Operator panel accepts plain English; the run uses role `operator` on the active Agent.
2. Read tools run immediately and are shown as collapsible tool lines ("checked disk usage").
3. Any change is proposed as one plan through ActionUI; the chat shows "Waiting for your confirmation" until the plan finishes.
4. If the Agent denies a step (`DENIED_BY_ACTOR/PROFILE`), the Operator explains and proposes an alternative or stops.
5. After a plan completes, the Operator reports the result in plain words using `actions.report`.
6. On a remote Agent without remote operator enabled, the panel says how to enable it (`symbiot remote-operator enable` on that machine).

## Plain-language layer
- Placeholder: "free up disk space, safely"
- "AGENT · plain english → plan → your confirm"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `tools.call (read)` | investigate |
| `actions.report` | results |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | plans |
| `AgentDirectory` | active agent |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Ask the Operator` | open panel |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `PlanView`, `ModelBadge`
- States to design: idle, investigating, waiting for confirm, done, denied, AI unavailable
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
