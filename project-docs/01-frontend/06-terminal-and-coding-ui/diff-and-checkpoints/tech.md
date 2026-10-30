# Tech Spec: Diffs, Approval and Checkpoints

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Local approval (coding changes are user-space files, not Agent actions); uses the same ConfirmDialog component for consistency.

## Target layout
- `app/src-tauri/src/workspace/checkpoints.rs` — —
- `app/src/features/coding/diff/` — —

## Proposed changes
### 1. Checkpoints
—

### 2. Diff UI
—

### 3. Apply/restore
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `diff_with_explanation` | component |
| 2 | `approval_by_mode` | component |
| 3 | `checkpoint_before_apply` | component |
| 4 | `restore_with_warning` | component |
| 5 | `rejected_kept` | component |

## Rollout / migration
None — new code.
