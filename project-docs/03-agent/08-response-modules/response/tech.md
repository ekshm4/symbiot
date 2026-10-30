# Tech Spec: Response

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `response` using shared `symbiot-nft` (netlink via `nftnl`/`rustables`).

## Target layout
- `crates/symbiot-nft/src/` — table/set management for `inet symbiot_*` tables
- `crates/modules/response/src/firewall.rs` — block/unblock
- `crates/modules/response/src/process.rs` — signals with guards
- `crates/modules/response/src/users.rs` — shadow edit with backup + restore
- `crates/modules/response/src/files.rs` — uses quarantine store API via tool call
- `crates/modules/response/src/services.rs` — systemd D-Bus

## Proposed changes
### 1. nft helper
Idempotent table creation, sets with timeouts.

### 2. Guards
Central refusal checks with plain reasons.

### 3. Tools
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `block_ip_with_undo` | integration-root |
| 2 | `block_safety_guard` | unit |
| 3 | `block_domain` | unit |
| 4 | `stop_kill_process_guarded` | unit |
| 5 | `lock_user_guarded` | unit |
| 6 | `remove_file_reversible` | unit |
| 7 | `restart_service` | unit |
| 8 | `dry_run_all` | unit |

## Rollout / migration
None — new code, no existing data or users.
