# Product Spec: Cloud Sources

**Section:** 01-frontend/11-settings · **Spec:** cloud-integrations-settings
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0
**Decisions:** D-047 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Add, test and remove the cloud accounts Symbiot reads audit logs from — off by default, with honest labeling that this sends requests out of the machine.

## Problem
`cloud-integrations` needs a careful setup screen: read-only credentials, a test before enabling, and clear labeling.

## Goals
- Off state that explains
- Add-source wizard per provider
- Source list with health
- Write-only credential fields

## Non-goals
- Creating cloud credentials for the user

## Behavior
1. With no sources, the view explains what cloud sources do and that enabling one sends requests from this machine to the provider.
2. The add wizard shows per-provider steps for a read-only credential; the credential is sent to the Agent's key store and never saved in `app.toml`; "Test" runs `cloud.test_source`, then "Enable" proposes `cloud.enable_source` (human only).
3. The source list shows provider, account, last poll, events today and health; "Remove" proposes `cloud.disable_source`, which deletes the credential.
4. While any source is enabled, the status bar shows an amber "CLOUD SOURCES ON" badge.
5. Credential fields are write-only: after saving, the view shows only "stored on the Agent".

## Plain-language layer
- "Cloud sources send requests from this machine to <provider> every 15 minutes to read your account's audit log."
- "stored on the Agent"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `cloud.list_sources` | list |
| `cloud.test_source` | test |
| `cloud.enable_source` | via ActionUI |
| `cloud.disable_source` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | enable/remove |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Add a cloud source` | opens wizard |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Credentials pass once through IPC to the Agent and are never stored or shown in the App. Human-only enable. Follows P1, P2, P6.

## Design references
- Components: `Panel`, `DataTable`, `Button`, `ConfirmDialog`
- States to design: off, wizard, testing, sources, source failing
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
