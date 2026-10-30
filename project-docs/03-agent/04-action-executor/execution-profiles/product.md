# Product Spec: Execution Profiles

**Section:** 03-agent/04-action-executor · **Spec:** execution-profiles
**Contracts:** action-schema@1.0.0, operator-permissions@1.2.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Named permission scopes that map each action category to auto, confirm or denied — three built-in, plus custom ones cloned from them.

## Problem
Confirming every harmless step creates friction; confirming none is dangerous. Users need to say once which kinds of actions they trust.

## Goals
- Built-ins: read-only, routine-maintenance, full-control
- Custom profiles by cloning
- Active profile always visible
- Rules for what custom profiles can relax

## Non-goals
- Per-user RBAC
- A policy language beyond the fixed category set

## Behavior
1. The three built-in profiles exist with the exact mappings in `action-schema.md` §5 and cannot be edited or deleted.
2. A fresh install's active profile is `routine-maintenance`.
3. `profiles.save` creates a custom profile from a built-in; setting any category to `auto` is allowed only for categories whose tools are all non-destructive, otherwise rejected with the category named.
4. Changing the active profile re-evaluates gates of all not-yet-executed steps in open plans immediately.
5. The active profile name is included in `system.status`.
6. Profile changes are forbidden to AI actors.

## Plain-language layer
- Profile names shown as "Read only", "Routine maintenance", "Full control"; header: "Profile: Routine maintenance"

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `profiles.list` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `profiles.set_active` | write | yes | human, remote_human |
| `profiles.save` | write | yes | human, remote_human |
| `profiles.delete` | write | yes (custom only) | human, remote_human |

## Events and alerts produced
None.

## Config
Under `[actions]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `actions.active_profile` | string | `routine-maintenance` | existing profile name |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
