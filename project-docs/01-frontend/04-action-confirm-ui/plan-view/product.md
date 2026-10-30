# Product Spec: Plan View

**Section:** 01-frontend/04-action-confirm-ui · **Spec:** plan-view
**Contracts:** app-feature-interface@1.0.0, action-schema@1.0.0, operator-permissions@1.2.0, tool-api@1.1.0
**Decisions:** —

## Summary
Show a plan as numbered steps with state, destructive tags and requester (incl. which AI model), with Run next step, Pause and Cancel — the prototype's AGENT panel.

## Problem
Users must see exactly what will happen, in order, and who asked for it.

## Goals
- Implements ActionUI.propose/open/proposeTool
- Step list with states
- Requester and model shown
- Live updates
- Report on completion

## Non-goals
- Editing step arguments (re-plan instead)

## Behavior
1. `ActionUI.propose` submits via `AgentClient.plan` and opens the Plan View; denials (whole plan rejected) show the denied step and reason.
2. Header shows the goal in quotes, e.g. “clean up docker images older than 30 days”, requester ("You", "Operator · <model>", "Rule <id>"), active profile, and "step <n> of <m> · confirm required before destructive steps".
3. Each step shows index, plain description, technical line (Pro), state visual per motion-and-states, and a DESTRUCTIVE tag when applicable.
4. "RUN NEXT STEP" confirms the next awaiting step (opening the confirm dialog for destructive steps); PAUSE and CANCEL map to Agent methods.
5. Copilot drafts show "Draft from Copilot" with an Adopt button that re-submits the plan as the human.
6. If a second model reviewed the plan, its review summary is shown above the steps.
7. On completion, the report line appears (e.g. "complete — 4.2 GB freed") and "every action logged to capture" footer links to the audit viewer.
8. Plans show the target machine name when more than one Agent is connected.

## Plain-language layer
- "AGENT — PLAN → CONFIRM → EXECUTE"
- "step 2 of 4 · confirm required before destructive steps"
- "complete — 4.2 GB freed"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `actions.plan / actions.get / actions.subscribe` | plans |
| `actions.confirm / cancel / pause / resume / retry_step / skip_step` | controls |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | implements |
| `AgentDirectory` | plans |

## Provides to other sections
- `ActionUI` service

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show open plans` | nav |
| `Run next step` | actions.confirm |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `PlanView`, `Button`, `RiskBadge`
- States to design: proposed, awaiting confirm, running, paused/failed, completed, cancelled, denied, draft (Copilot)
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
