# Tech Spec: Audit Log

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `AuditLog` on its own table with a single-writer task.

## Target layout
- `crates/symbiot-executor/src/audit/mod.rs` — `AuditLogImpl`, writer task
- `crates/symbiot-executor/src/audit/chain.rs` — canonical JSON (RFC 8785) + hashing
- `crates/symbiot-executor/src/audit/prune.rs` — segment pruning

## Proposed changes
### 1. Writer
Serialized appends; head hash cached.

### 2. Canonicalization
JCS implementation with tests.

### 3. Verify + query
Streaming verification.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `every_action_audited` | unit |
| 2 | `hash_chain` | unit |
| 3 | `verify_detects_tamper` | unit |
| 4 | `append_only_with_pruning_marker` | unit |
| 5 | `audit_query` | unit |
| 6 | `audit_redacted` | unit |

## Rollout / migration
None — new code, no existing data or users.
