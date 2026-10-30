# Tech Spec: Encrypted Storage

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `Store` and `ModuleStore`. Pipeline and executor own their table schemas but register migrations through this spec's API.

## Target layout
- `crates/symbiot-runtime/src/storage/db.rs` — SQLCipher connection pool (`rusqlite` with `bundled-sqlcipher`), WAL, pragmas
- `crates/symbiot-runtime/src/storage/keys.rs` — key creation, permission checks
- `crates/symbiot-runtime/src/storage/migrations.rs` — `register_migrations(owner, &[Migration])`, runner
- `crates/symbiot-runtime/src/storage/kv.rs` — namespaced KV
- `crates/symbiot-runtime/src/storage/blobs.rs` — encrypted blob files
- `crates/symbiot-runtime/src/storage/retention.rs` — hourly job, disk watermark monitor

## Proposed changes
### 1. Keys and DB open
Key lifecycle + SQLCipher open with verification.

### 2. Migrations
Owner-scoped version table `schema_versions(owner, version)`.

### 3. KV and blobs
Namespace prefixing; blob streaming encrypt/decrypt.

### 4. Retention and disk guard
Scheduled deletes in batches of 10k; statvfs watermark.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `key_created_with_permissions` | unit |
| 2 | `key_permission_guard` | unit |
| 3 | `db_encrypted_at_rest` | unit |
| 4 | `migrations_ordered` | unit |
| 5 | `namespace_isolation` | unit |
| 6 | `retention_limits` | unit |
| 7 | `disk_full_pause_resume` | unit |
| 8 | `crash_consistency` | integration |
| — | `insert_20k_events_per_sec` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
