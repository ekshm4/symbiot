# Product Spec: Paired Devices

**Section:** 01-frontend/02-connections-ui · **Spec:** paired-devices-ui
**Contracts:** app-feature-interface@1.0.0, auth-and-pairing@1.0.0, tool-api@1.1.0
**Decisions:** D-018 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
See every App and client paired with each Agent — role, fingerprint, when it last connected — and revoke access in one confirmed step.

## Problem
Pairing is done from the CLI and `pairing.list_clients` / `revoke_client` exist, but no screen shows who can reach a machine or lets the user cut them off.

## Goals
- List paired clients per Agent
- Revoke through ActionUI
- Guard against locking yourself out
- Clear path to add a machine

## Non-goals
- Creating pairing codes (done on the machine with `symbiot pair`)
- Role editing (revoke and re-pair)

## Behavior
1. For each Agent, the view lists paired clients: name, role (owner/viewer), fingerprint in groups of four, paired date, last seen, and a "this App" marker.
2. "Revoke access" proposes `pairing.revoke_client` through ActionUI with the text "Revoke <name>? It will be disconnected now and must be paired again to reconnect."
3. Revoking this App's own pairing needs a second confirmation that says the App will lose access to that machine.
4. "Add machine" opens the pairing flow and shows the command to run on the other machine: `sudo symbiot pair --role owner`.
5. Viewer-role connections see the list read-only with no revoke control.
6. Clients not seen for 90 days show "not seen for 3 months" as a hint.

## Plain-language layer
- "Revoke <name>? It will be disconnected now and must be paired again to reconnect."
- "not seen for 3 months"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `pairing.list_clients` | list |
| `pairing.revoke_client` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | Agents and roles |
| `ActionUI` | revoke |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show paired devices` | nav |
| `Revoke a paired device` | pairing.revoke_client |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Button`, `ConfirmDialog`
- States to design: empty, list, viewer read-only, revoking self
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
