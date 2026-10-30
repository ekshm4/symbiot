# Product Spec: Add a Machine (Pairing)

**Section:** 02-backend/01-agent-connections · **Spec:** agent-discovery-and-pairing
**Contracts:** app-feature-interface@1.0.0, app-agent-protocol@1.0.0, tool-api@1.1.0, auth-and-pairing@1.0.0
**Decisions:** —

## Summary
Detect the local Agent automatically, and add remote machines by entering the address and one-time code shown by `symbiot pair`.

## Problem
Non-experts must connect a Raspberry Pi or VPS safely in under a minute.

## Goals
- Auto-detect local Agent
- Add-machine flow
- Fingerprint confirmation
- Remove machine
- Friendly errors

## Non-goals
- Network scanning for Agents
- Pairing without the Agent's CLI

## Behavior
1. If `/run/symbiot/symbiotd.sock` exists and is accessible, "this machine" is added automatically; if it exists but access is denied, the App shows the group fix ("sudo usermod -aG symbiot $USER", then log out/in).
2. If no local Agent exists, onboarding shows how to install it (link to installer instructions) and the App still opens.
3. Add machine asks for name, address[:port] and pairing code; the App generates its client certificate (in Rust, key in keyring) and performs the exchange.
4. Before finishing, the App shows the Agent fingerprint's first 16 hex chars and asks the user to check it matches the CLI output.
5. Wrong code, lockout, unreachable host and certificate mismatch each have a plain error with a next step.
6. Remove machine deletes its keys from the keyring and its entry from `agents.toml`.

## Plain-language layer
- "Add a machine: on that machine run `sudo symbiot pair`, then enter the address and code it shows."
- "Check this matches what your machine shows: 3F2A 91C0 5B7E D204"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `pairing.exchange (pre-auth)` | pairing |

## Services used
| Service | Use |
|---|---|
| `SettingsStore` | agents.toml |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Modal`, `Button`, `EmptyState`
- States to design: local found, local permission denied, no local agent, pairing, pairing failed, paired
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
