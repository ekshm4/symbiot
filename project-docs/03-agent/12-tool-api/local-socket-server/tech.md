# Tech Spec: Local Socket Server

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
tokio UnixListener; codec = newline-delimited JSON with length cap.

## Target layout
- `crates/symbiot-toolapi/src/local.rs` — listener + peercred
- `crates/symbiot-toolapi/src/codec.rs` — framing
- `crates/symbiot-toolapi/src/session.rs` — per-connection state, handshake
- `crates/symbiot-toolapi/src/dispatch.rs` — method table → services

## Proposed changes
### 1. Codec
Fuzzed.

### 2. Session + handshake
—

### 3. Dispatch
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `socket_permissions` | unit |
| 2 | `peercred_group_check` | unit |
| 3 | `hello_first` | unit |
| 4 | `framing_limits` | unit |
| 5 | `dispatch_rules` | unit |
| 6 | `actor_declaration` | unit |
| 7 | `client_limit` | unit |
| — | `fuzz_codec_10m` | fuzz |

## Rollout / migration
None — new code, no existing data or users.
