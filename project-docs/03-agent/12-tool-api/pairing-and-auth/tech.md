# Tech Spec: Pairing and Client Management

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Pairing runs on the remote listener with a special pre-auth method `pairing.exchange` allowed only during an active code window.

## Target layout
- `crates/symbiot-toolapi/src/pairing.rs` — codes, exchange, lockout
- `crates/symbiot-toolapi/src/clients.rs` — client store

## Proposed changes
### 1. Codes + lockout
—

### 2. Exchange
—

### 3. Store + revoke
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `pairing_code_generation` | unit |
| 2 | `pairing_exchange` | unit |
| 3 | `pairing_lockout` | unit |
| 4 | `agent_identity` | unit |
| 5 | `list_and_revoke` | unit |
| 6 | `pairing_audited` | unit |

## Rollout / migration
None — new code, no existing data or users.
