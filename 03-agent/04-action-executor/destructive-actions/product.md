# Product Spec: Destructive Actions and Undo

**Section:** 03-agent/04-action-executor · **Spec:** destructive-actions
**Contracts:** action-schema@1.0.0, operator-permissions@1.2.0, agent-internal-interfaces@1.0.0
**Decisions:** D-016 (Proposed), D-017 (Proposed)

## Summary
Guarantee destructive steps are always confirmed, keep a registry of how to undo each reversible step, and offer one-click undo.

## Problem
Non-coders can't judge consequences; the safety net is honest labeling plus undo wherever possible.

## Goals
- Effect can only be raised, never lowered
- Undo registry
- `actions.undo_step`
- Plain 'can I undo?' data for confirm dialogs

## Non-goals
- Undo for irreversible tools (they must say so)
- System snapshots

## Behavior
1. A step's `effect` equals its tool's effect or higher; a draft that lowers it is rejected with `INVALID_ARGS`.
2. Destructive steps are gate `confirm` under every profile, except `kill_switch.engage` by `operator` when D-016's setting is on and its conditions hold.
3. After a reversible step succeeds, its `ToolResult.undo` is stored with the step.
4. `actions.undo_step` creates a new one-step plan calling the stored undo tool, gated like any plan, linked to the original step.
5. Steps with `reversible: false` are marked so in the plan data for the confirm dialog ("Can I undo it? No").

## Plain-language layer
- Confirm: "<Verb> <object>? What will happen: <description>. Can I undo it? Yes, with one click | No."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `actions.undo_step` | write | n/a (creates plan) | human, remote_human, operator |

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
