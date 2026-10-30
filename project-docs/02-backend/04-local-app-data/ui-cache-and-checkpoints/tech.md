# Tech Spec: UI Cache and Checkpoint Storage

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Backend service used by every view through `AgentClient` read paths; also owns cleanup of the checkpoint folder.

## Target layout
- `app/src-tauri/src/appdata/cache/mod.rs` — `CacheService`, per-Agent SQLite files, caps
- `app/src-tauri/src/appdata/checkpoints_gc.rs` — retention for checkpoint folders
- `app/src/services/cache.ts` — facade + `cachedAt` metadata for views

## Proposed changes
### 1. Cache store
Write-through from live results; read on startup and offline.

### 2. Caps and deletion
Size caps, Agent removal hook.

### 3. Checkpoint retention and clear
Pruning job and clear command.

## Data and contracts
App-local types only (`CachedPage<T>` with `cachedAt`).

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `cached_label_until_live` | unit |
| 2 | `never_written_back` | unit |
| 3 | `redacted_only_mode_0600` | unit |
| 4 | `cap_and_agent_removal` | unit |
| 5 | `checkpoint_prune` | unit |
| 6 | `clear_keeps_library` | unit |

## Rollout / migration
None — new code, no existing data or users.
