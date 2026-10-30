# Product Spec: Execution Profiles

**Section:** 01-frontend/11-settings · **Spec:** execution-profiles-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, action-schema@1.0.0, operator-permissions@1.2.0
**Decisions:** D-017 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
See and choose how much Symbiot may do without asking — Read only, Routine maintenance or Full control — and make custom profiles safely.

## Problem
Profiles decide which actions run automatically, but no screen showed them or let a person switch.

## Goals
- Show the active profile and mappings
- Switch profiles
- Clone to custom with guard rails
- Delete custom

## Non-goals
- Per-tool permissions (profiles are per category)

## Behavior
1. The header reads "Profile: <name>"; the three built-in profiles (Read only, Routine maintenance, Full control) show their category → auto / confirm / denied mapping read-only.
2. "Use this profile" proposes `profiles.set_active` and notes that open plans are re-checked immediately.
3. "Make a custom copy" opens an editor; setting a category to auto is blocked when that category contains destructive tools, naming the category; saving proposes `profiles.save`.
4. Custom profiles can be deleted (`profiles.delete`).
5. AI roles see the active profile but no controls.

## Plain-language layer
- "Profile: Routine maintenance"
- "Auto isn't allowed for 'Delete files' — it contains actions that can't be undone."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `profiles.list` | list |
| `profiles.set_active` | via ActionUI |
| `profiles.save` | via ActionUI |
| `profiles.delete` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | changes |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Change execution profile` | profiles.set_active |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Segmented`, `Button`
- States to design: built-in, custom editing, blocked auto
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
