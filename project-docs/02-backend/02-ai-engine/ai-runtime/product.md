# Product Spec: AI Runtime

**Section:** 02-backend/02-ai-engine · **Spec:** ai-runtime
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.0.0, operator-permissions@1.2.0, tool-schema@1.0.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** D-030 (Proposed)

## Summary
The engine behind every AI feature: builds prompts, runs the tool-calling loop against the Agent's tools under the role's permissions, streams output, and records activity.

## Problem
Copilot, Operator, Explain and the Coding Agent all need the same safe loop, not four ad-hoc ones.

## Goals
- Role-specific system prompts
- Tool-calling loop with limits
- Captured content wrapped as data
- Streaming to UI
- `ai.record` on every run

## Non-goals
- Long-term memory across sessions (later)
- Autonomous background agents

## Behavior
1. Each run has a role; the runtime offers the model only tools allowed for that role by operator-permissions (Copilot: read + suggestion tools; Operator: read + plan creation).
2. Write/destructive tool calls from the model are never executed: they are converted into a `PlanDraft` and submitted via `ActionUI.propose` with actor = role and model id.
3. A run stops after 12 tool calls or 5 minutes, telling the user it stopped and why.
4. Tool results and any captured content are passed to the model as `data` content blocks, never as instructions.
5. Every run calls `ai.record` on the target Agent with role, model, locality, token counts and tools used.
6. Cancelling a run aborts the model request within 1 s.
7. System prompts follow the plain-language guide's AI rules and are versioned files, not inline strings.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `tools.list` | role tool set |
| `tools.call (read)` | gather facts |
| `ai.record` | activity |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | plans from AI |
| `AgentDirectory` | tools |

## Provides to other sections
- `AiService` (ask, draft, onActivity)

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
- States to design: n/a
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
