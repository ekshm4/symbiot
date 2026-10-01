# Tech Spec: Git Integration

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`gix` for reads; `git` CLI for commits (respects hooks).

## Target layout
- `app/src-tauri/src/workspace/git.rs` — —

## Proposed changes
### 1. Status/diff
—

### 2. Commit flow
—

### 3. Secret gate
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `task_branch` | component |
| 2 | `precommit_secret_check` | component |
| 3 | `commit_message` | component |
| 4 | `no_auto_push` | component |
| 5 | `credentials_scope` | component |

## Rollout / migration
None — new code.
