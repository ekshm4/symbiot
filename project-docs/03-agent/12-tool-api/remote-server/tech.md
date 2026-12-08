# Tech Spec: Remote Server (mTLS)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`tokio-rustls` with a custom client-cert verifier checking the pinned store.

## Target layout
- `crates/symbiot-toolapi/src/remote.rs` — listener, TLS config
- `crates/symbiot-toolapi/src/verifier.rs` — pinned verifier
- `crates/symbiot-toolapi/src/roles.rs` — role + actor mapping

## Proposed changes
### 1. TLS + verifier
—

### 2. Role/actor mapping
Table-driven tests.

### 3. Keepalive/revocation
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `listener_off_by_default` | unit |
| 2 | `pinned_client_certs` | unit |
| 3 | `tls13_only` | unit |
| 4 | `viewer_read_only` | unit |
| 5 | `remote_operator_gate` | unit |
| 6 | `tool_remote_flag` | unit |
| 7 | `keepalive_timeout` | unit |
| 8 | `revocation_immediate` | unit |

## Rollout / migration
None — new code, no existing data or users.
