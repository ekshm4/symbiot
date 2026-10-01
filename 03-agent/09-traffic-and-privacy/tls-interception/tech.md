# Tech Spec: TLS Interception (opt-in per app)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`rcgen` for CA/leaves, `rustls` both sides; trust-store helpers per distro family; NSS via `certutil` invoked with fixed args.

## Target layout
- `crates/symbiot-proxy/src/mitm.rs` — TLS termination + re-origination
- `crates/modules/traffic/src/ca.rs` — CA lifecycle
- `crates/modules/traffic/src/truststores.rs` — install/remove per store, with a record of where it was installed

## Proposed changes
### 1. CA lifecycle
—

### 2. Trust stores
Idempotent add/remove with ledger.

### 3. MITM path
—

### 4. Pinning detection
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `ca_generated_locally` | unit |
| 2 | `ca_installed_listed` | integration-root |
| 3 | `scope_limited` | unit |
| 4 | `pinning_auto_bypass` | unit |
| 5 | `upstream_validation` | unit |
| 6 | `ca_removed_on_disable` | integration-root |
| 7 | `leaf_cache_memory_only` | unit |

## Rollout / migration
None — new code, no existing data or users.
