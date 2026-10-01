# Product Spec: PLAN → CONFIRM → EXECUTE

**Section:** 03-agent/04-action-executor · **Spec:** plan-confirm-execute
**Contracts:** action-schema@1.0.0, operator-permissions@1.2.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Accept plan drafts from any actor, validate and gate every step, wait for human confirmation where required, and execute steps strictly in order.

## Problem
Humans, AI roles, rules and remote clients all want to change the system; without one strict gatekeeper, a single bug or prompt injection could do damage.

## Goals
- Implements `ActionService`
- Validation against tool schemas
- Gate computation
- Ordered execution
- Pause on failure
- Plan events

## Non-goals
- Deciding what the plan should be (AI layer / modules)
- Confirmation UI (App/CLI)

## Behavior
1. `plan()` validates each step's tool exists, args match its input schema, and step count ≤ 20; the first failure rejects the whole plan naming the step.
2. Each step's gate is the strictest of: the active profile's mapping for its category, `confirm` if effect is destructive, and the actor rule from operator-permissions.
3. A plan containing any `denied` step is rejected with `DENIED_BY_PROFILE` or `DENIED_BY_ACTOR` and the step id.
4. Plans from `copilot` are stored with state `draft` and cannot start; a human must re-submit (adopt) them, which re-validates with the human as requester.
5. Steps run strictly in order; a step with gate `confirm` enters `awaiting_confirm` and nothing after it runs until it is confirmed, skipped or the plan is cancelled.
6. `confirm` is accepted only from actors `human` or `remote_human` with role owner; AI actors receive `DENIED_BY_ACTOR`.
7. `confirm` with `all_remaining_non_destructive` confirms pending non-destructive steps only; destructive steps still require their own confirmation.
8. A failed step sets the plan to `paused`; `retry_step`, `skip_step` or `cancel` continue it.
9. A step whose tool exceeds its `timeout_ms` fails with `TIMEOUT`.
10. Every plan and step state change emits an `action/*` event and an audit record.

## Plain-language layer
- Plan header: "<title> · step <n> of <m> · confirm required before destructive steps"
- Denied: "I can't do step <n> — it isn't allowed by the <profile> profile."
- Done: "complete — <report>"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `actions.report` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `action/start` | plan starts |
| `action/change` | step state changes |
| `action/end` | plan completes/fails/cancels |
| `action/denied` | plan rejected |

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
The executor is the only holder of a `ToolRouter` handle allowed to invoke non-read tools (enforced by a capability token type only the executor can construct).

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
