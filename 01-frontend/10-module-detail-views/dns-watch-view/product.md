# Product Spec: DNS Watch

**Section:** 01-frontend/10-module-detail-views · **Spec:** dns-watch-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Suspicious lookups explained: machine-generated names, look-alike domains, NXDOMAIN storms and beaconing — with the reasons behind each score and a way to mark a domain as fine.

## Problem
DNS Watch can explain its scores and accept allow-list entries, but no screen offered either.

## Goals
- Recent flagged lookups
- Score breakdown
- Allow a domain
- Beaconing pattern view

## Non-goals
- A full DNS query log (Event Stream covers it)

## Behavior
1. `dns_watch.list_recent` shows domain, program, tag (DGA, look-alike of <target>, NXDOMAIN storm, beaconing), score and time.
2. "Why?" shows `dns_watch.explain_domain` components (entropy, digit ratio, bigram score, edit distance and target, interval regularity) as plain sentences with the numbers.
3. "This domain is fine" proposes `dns_watch.allow_domain` through ActionUI.
4. Beaconing items show the query interval pattern as a small dot timeline.
5. Filters by tag and program.

## Plain-language layer
- "<domain> looks like <target> but isn't. It could be a phishing site."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `dns_watch.list_recent` | list |
| `dns_watch.explain_domain` | why |
| `dns_watch.allow_domain` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | allow domain |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show suspicious lookups` | nav |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `Panel`, `Button`
- States to design: none flagged, list, why open
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
