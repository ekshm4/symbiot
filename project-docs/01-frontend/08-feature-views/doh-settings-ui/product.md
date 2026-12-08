# Product Spec: Encrypted DNS (DoH) Settings

**Section:** 01-frontend/08-feature-views · **Spec:** doh-settings-ui
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Turn encrypted DNS on for chosen apps or the whole machine, pick the resolver and the failure behavior, in plain words.

## Problem
`privacy.set_doh` and `privacy.doh_status` exist in the Agent, but no screen used them.

## Goals
- Show current DoH state
- Choose resolver, scope and failure mode
- Apply through ActionUI
- Explain what stays visible

## Non-goals
- Blocking apps' own built-in DoH
- DNS blocklists

## Behavior
1. The view shows the current state from `privacy.doh_status`: off, on for apps (with the app list), on for the whole machine, or upstream failing (with the fallback in use).
2. A resolver picker offers presets (Cloudflare 1.1.1.1, Quad9) and a custom URL that must start with `https://`.
3. The failure choice reads "Keep working with normal DNS if the encrypted resolver is down (recommended)" or "Stop DNS until the encrypted resolver is back".
4. Apply proposes `privacy.set_doh` through ActionUI and then shows "Your DNS lookups now go through an encrypted resolver (<name>). Your network provider can't see which sites you look up."
5. A note says Symbiot still sees every lookup on this machine and that the resolver is added to the Kill Switch allowlist automatically.
6. When the upstream fails, a WATCH banner shows how long it has been failing.

## Plain-language layer
- "Your DNS lookups now go through an encrypted resolver (<name>). Your network provider can't see which sites you look up."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `privacy.doh_status` | state |
| `privacy.set_doh` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | apply |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Turn on encrypted DNS` | opens this view |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Panel`, `Segmented`, `Toggle`, `Button`
- States to design: off, on (apps), on (machine), upstream failing
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
