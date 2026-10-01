# Tech Spec: Add a Machine (Pairing)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Pairing runs in Rust.

## Target layout
- `app/src-tauri/src/agents/pairing.rs` — cert gen (rcgen), exchange, keyring
- `app/src/features/connections/AddMachine.tsx` — flow UI

## Proposed changes
### 1. Local detection
—

### 2. Pairing
—

### 3. UI flow
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `local_autodetect` | component |
| 2 | `no_local_agent` | component |
| 3 | `add_machine_flow` | e2e |
| 4 | `fingerprint_check` | component |
| 5 | `pairing_errors` | component |
| 6 | `remove_machine` | component |

## Rollout / migration
None — new code.
