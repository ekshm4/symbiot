# Section: 02-backend/04-local-app-data

**New in the rebuild.**

## Purpose
Everything the App keeps on disk for itself, on the App's Rust side: the local library of saved commands and notebooks (Symbiot's local-only replacement for Warp Drive), and the per-Agent read cache and checkpoint retention that make views open instantly and keep disk use bounded. Nothing here is ever synced or sent to an Agent.

## Owns
- `app/src-tauri/src/appdata/`
- `app/src/services/library.ts`
- `app/src/services/cache.ts`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/terminal-protocol.md` | 1.0.0 |
| `00-foundation/contracts/workspace-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-050 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit` (fake `AgentDirectory`, fake `TerminalService` redaction detector)

## Specs in this section (build order)
1. `saved-commands-store/` — Local SQLite library of saved commands and notebooks with versions, secret check and file export/import.
2. `ui-cache-and-checkpoints/` — Per-Agent read cache for instant and offline views, and checkpoint retention.

## Agent tools called
None — this section never talks to an Agent.

## Provides (services / exports for other sections)
- `LibraryService` (saved-commands-store) — used by `01-frontend/06-terminal-and-coding-ui`
- `CacheService` (ui-cache-and-checkpoints) — used by every view through the `AgentClient` read path, and by `01-frontend/11-settings/storage-and-retention`

## Section budget
Library search < 50 ms for 10,000 items; cache read at startup < 100 ms per Agent; no network I/O.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Runs standalone against the listed fakes
- [ ] No network request is made by this section (network namespace closed in tests)
- [ ] Every file written has mode 0600

## Do not touch
- Checkpoint creation (`01-frontend/06-terminal-and-coding-ui/diff-and-checkpoints`)
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
