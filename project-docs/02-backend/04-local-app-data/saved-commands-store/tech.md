# Tech Spec: Saved Commands Store

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
A Rust service in the App's backend; the UI lives in `01-frontend/06-terminal-and-coding-ui/saved-commands-and-notebooks`.

## Target layout
- `app/src-tauri/src/appdata/library/mod.rs` — `LibraryService` IPC commands
- `app/src-tauri/src/appdata/library/schema.sql` — tables: commands, notebooks, notebook_versions, tags
- `app/src/services/library.ts` — TypeScript facade used by the UI

## Proposed changes
### 1. Schema and store
SQLite with migrations and 0600 file mode.

### 2. Secret check
Reuse the terminal redaction detector; block on hit.

### 3. Versions and export/import
Version ring, restore, JSON/Markdown format with validation.

## Data and contracts
Adds `SavedCommand` and `Notebook` TypeScript types in `app/src/contracts/library.ts` (App-local, not a shared contract).

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `file_mode_and_no_network` | unit |
| 2 | `command_params_roundtrip` | unit |
| 3 | `notebook_versions_restore` | unit |
| 4 | `secret_blocks_save` | unit |
| 5 | `export_import_validated` | unit |
| 6 | `ipc_only_access` | unit |

## Rollout / migration
None — new code, no existing data or users.
