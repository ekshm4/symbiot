# Product Spec: Deep Inspection Consent

**Section:** 01-frontend/08-feature-views · **Spec:** deep-inspection-consent
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, proxy-policy-format@1.0.0
**Decisions:** D-028 (Proposed)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
The one screen where a person turns on deep (TLS) inspection for a single app — the most sensitive power in Symbiot — showing exactly what happens, where the local certificate goes, and how to undo it.

## Problem
Decrypting an app's traffic is powerful and risky. A toggle in settings hides the consequences; P1 and P2 require it to be explicit, per app, human-only and fully removable.

## Goals
- Full disclosure before enabling
- Explicit acknowledgement
- Human-only confirm
- Manage bypasses and turn off from the same place
- Always-visible badge while on

## Non-goals
- Enabling several apps at once
- Exporting the certificate

## Behavior
1. The screen opens for exactly one app, from Watched Apps, from the privacy policy nudge, or from the palette.
2. It shows the exact confirm text from tls-interception and lists every trust store from `traffic.ca_status` that the certificate will be added to (system store, each user NSS database, each Firefox profile), plus the default bypass categories (banking, OS updates).
3. The confirm button stays disabled until the person ticks "I understand Symbiot will decrypt <app>'s web traffic on this machine"; confirming proposes `traffic.enable_interception` through ActionUI as a human-only action.
4. An AI role may open the screen with a reason, but the confirm control is not available to it.
5. After enabling, the screen shows status, the app's bypass list with add and remove (`traffic.bypass_domain`), pinning bypass notices, and "Turn off and remove certificate" (`traffic.disable_interception`), which lists every store it will be removed from.
6. While any app has deep inspection on, the status bar shows an amber "DEEP INSPECTION ON · <n> apps" badge that opens this screen.

## Plain-language layer
- "Turn on deep inspection for Chrome? Symbiot will create a private certificate that only exists on this machine and add it to: <list>. This lets Symbiot read Chrome's web headers locally. You can turn it off and remove the certificate anytime."
- "<domain> refuses inspection (it uses certificate pinning), so Symbiot lets it through untouched."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `traffic.ca_status` | stores and status |
| `traffic.enable_interception` | via ActionUI, human only |
| `traffic.disable_interception` | via ActionUI |
| `traffic.bypass_domain` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | confirm |
| `AiService` | reason shown when an AI opened the screen |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Turn on deep inspection for an app` | opens this screen |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Human-only confirm (the tool itself rejects AI actors). The certificate key is never shown or exported. Follows P1, P2, P3.

## Design references
- Components: `Panel`, `ConfirmDialog`, `Toggle`, `DataTable`
- States to design: before enabling, acknowledged, enabled, pinning bypass, turning off
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
