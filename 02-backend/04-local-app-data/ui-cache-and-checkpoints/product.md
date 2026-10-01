# Product Spec: UI Cache and Checkpoint Storage

**Section:** 02-backend/04-local-app-data · **Spec:** ui-cache-and-checkpoints
**Contracts:** app-feature-interface@1.0.0, workspace-schema@1.0.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Keep a small read cache of each Agent's recent data so views open instantly and stay readable while an Agent is offline, and manage the size and retention of workspace checkpoints — all under `~/.local/share/symbiot/`.

## Problem
The architecture says the App stores only a cache, but no spec owned that cache, its limits, or how checkpoints are cleaned up; without it, startup shows empty screens and disk use grows forever.

## Goals
- Per-Agent read cache, clearly marked as cached
- Never written back to an Agent
- Size caps and cleanup
- Checkpoint retention
- One place to clear local data

## Non-goals
- Being a second source of truth
- Offline actions against Agents
- Creating checkpoints (diff-and-checkpoints does that)

## Behavior
1. The App keeps, per Agent, the last 24 h of alerts, the last 1,000 events, the last status and the latest destinations and rollup snapshots in `~/.local/share/symbiot/cache/<agent-id>.db`, and views render them with the label "cached · as of <time>" until live data arrives.
2. When the Agent connects, cached items are replaced by live results; nothing from the cache is ever sent to an Agent.
3. Only already-redacted Agent data is cached; cache files have mode 0600.
4. Each Agent's cache is capped at `cache.max_mb`, dropping oldest items first; removing a paired Agent deletes its cache.
5. Checkpoints written by diff-and-checkpoints under `~/.local/share/symbiot/checkpoints/<workspace-id>/` are pruned to the newest `checkpoints.keep` per workspace, and their total size is reported to Settings.
6. `CacheService.clear({caches, checkpoints})` deletes the chosen local data after confirmation and never touches saved commands.

## Plain-language layer
- "cached · as of 14:02"
- "Clear local data? Cached views and code checkpoints will be deleted. Saved commands are kept."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | Agent ids and removal events |

## Provides to other sections
- `CacheService` (read, write-through from live data, sizes, clear)

## Palette commands
None.

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `cache.max_mb` | int | `200` | 20–5000 |
| `checkpoints.keep` | int | `50` | 5–1000 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Cache holds redacted data only; mode 0600; deleted with its Agent. Follows P1, P6.

## Design references
- Components: `Toast`
- States to design: cached, live, clearing
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
