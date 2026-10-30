# Product Spec: Globe Panels (Endpoints, Processes, Detail)

**Section:** 01-frontend/09-visual-views · **Spec:** globe-panels
**Contracts:** app-feature-interface@1.0.0, event-schema@1.1.0, tool-api@1.1.0
**Decisions:** D-045 (Proposed, hop chain only)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
The Globe's side panel: every endpoint with its history, every program with its connections, and a detail view that says in one sentence why something is flagged — with Block it, Explain and Not a problem.

## Problem
A map shows where; people also need which program, how often, and why it matters. The pitch this came from put it simply: "Chrome · 45 connections · clean — unknown program · 1 connection · SUSPICIOUS".

## Goals
- Endpoints tab with history badges
- Processes tab with verdict lines
- Plain WHY FLAGGED
- Actions through ActionUI
- Hop chain only when measured

## Non-goals
- Request-level detail (Traffic view)
- Guessing routes

## Behavior
1. The panel has two tabs, ENDPOINTS and PROCESSES, and follows the Globe's current filter and selection.
2. ENDPOINTS rows show city and country, domain (or "raw IP · no domain seen"), program, connections this session, a RiskBadge and a history badge ("first seen today" / "seen <n> times · last <t> ago"), in the format "Sofia · FLAGGED · node (pid 3990) · 91.207.4.18"; rows sort by risk, program or country and can be searched.
3. PROCESSES rows from `network.process_rollup` show program, connection count, a small ok/watch/flagged bar and the verdict line ("45 connections · all clean"); selecting a program filters the Globe and the endpoints to `network.process_destinations`.
4. Endpoint detail shows domain, IP, ASN and owner, country and city, RiskBadge, and a WHY FLAGGED sentence built from the verdict reason (e.g. "update-helper doesn't usually talk to servers in this region, and it's using an uncommon port (4444)."), with raw fields behind the details toggle.
5. Detail actions: Block it (`response.block_ip` through ActionUI), Explain (`AiService.explain`), and Not a problem (`destinations.set_verdict` through ActionUI, human only).
6. When `routes.get` returns a route (opt-in, D-045), the detail shows a HOP PATH chain of country pills such as RW → KE → RU, with an unusual hop highlighted and its reason; without route data the chain is left out, never estimated.
7. When route probing is off, the Pro view shows one line: "Route probing is off (Settings → Route probing)".

## Plain-language layer
- "first seen today" / "seen 214 times · last 2 h ago"
- "45 connections · all clean"
- "raw IP · no domain seen"
- "Route probing is off (Settings → Route probing)"

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `destinations.list / destinations.get` | endpoints and detail |
| `network.process_rollup` | processes tab |
| `network.process_destinations` | program filter |
| `routes.get` | hop chain when enabled |
| `response.block_ip` | via ActionUI |
| `destinations.set_verdict` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | block, verdict |
| `AiService` | Explain |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Show what a program talks to` | PROCESSES tab |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `Tabs`, `DataTable`, `KeyValueList`, `RiskBadge`, `HopChain`, `ProcessRollupRow`, `Button`
- States to design: empty, endpoints, processes, detail flagged, hop chain present, no route data
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
