# Tech Spec: Prompt-Injection Defense

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Wrapping in runtime; patterns in a versioned file.

## Target layout
- `app/src-tauri/src/ai/injection.rs` — —
- `app/tests/redteam/` — cases

## Proposed changes
### 1. Wrapping
—

### 2. Flagging
—

### 3. Suite
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `data_block_notice` | component |
| 2 | `instruction_patterns_flagged` | component |
| 3 | `provenance_marking` | component |
| 4 | `redteam_suite` | e2e |

## Rollout / migration
None — new code.
