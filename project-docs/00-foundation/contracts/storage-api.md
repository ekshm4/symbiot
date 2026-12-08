# Contract: Storage API

**Version:** 1.1.0 · **Status:** Draft-frozen (1.1.0 additive, rebuild)
**Used by:** 03-agent/01 (implements), all Agent modules (via ModuleContext.store), 03-agent/03, 03-agent/04, 03-agent/11

## 1. Backing store (D-032, proposed)

SQLCipher database `/var/lib/symbiot/symbiot.db`, key in
`/var/lib/symbiot/keys/storage.key`. Large blobs (models, datasets, file
diffs) under `/var/lib/symbiot/blobs/`, encrypted with the same key.

## 2. Logical stores

| Store | Owner | Access |
|-------|-------|--------|
| `events` | 03-agent/03 | append + query |
| `alerts` | 03-agent/03 | insert + status update |
| `plans` | 03-agent/04 | executor only |
| `audit` | 03-agent/04 | append-only; no update/delete API exists |
| `labels` | 03-agent/11 | human label writes |
| `models`, `datasets` | 03-agent/11 | |
| `inventory` | system_map | snapshot + diff |
| `destinations` | 03-agent/03 (known-destinations-cache) | upsert + query; one record per destination (added 1.1.0) |
| `kv:<module_id>` | each module | its own namespace only |
| `blobs:<module_id>` | each module | its own namespace only |

## 3. Module-facing API

```rust
pub trait ModuleStore: Send + Sync {
    async fn kv_get(&self, key: &str) -> Result<Option<Vec<u8>>, StoreError>;
    async fn kv_put(&self, key: &str, value: &[u8]) -> Result<(), StoreError>;   // ≤ 1 MB
    async fn kv_delete(&self, key: &str) -> Result<(), StoreError>;
    async fn kv_list(&self, prefix: &str, limit: usize) -> Result<Vec<String>, StoreError>;
    async fn blob_put(&self, name: &str, data: impl AsyncRead) -> Result<BlobRef, StoreError>; // ≤ 2 GB
    async fn blob_get(&self, r: &BlobRef) -> Result<impl AsyncRead, StoreError>;
    async fn blob_delete(&self, r: &BlobRef) -> Result<(), StoreError>;
}
```

Events are written only through `ModuleContext.emit` (pipeline), never
directly.

## 4. Query API (pipeline-owned, used by Tool API)

```rust
async fn query_events(filter: Condition, from: Ts, to: Ts, limit: u32, cursor: Option<Cursor>, order: Order)
    -> Result<Page<Event>, StoreError>;
async fn get_event(id: &str) -> Result<Option<Event>, StoreError>;
```

Indexed fields (minimum): `@timestamp`, `event.category`, `event.type`,
`event.module`, `process.name`, `process.pid`, `destination.ip`,
`dns.question.name`, `file.path`, `symbiot.labels.training`.

## 5. Retention (defaults, configurable)

| Data | Default |
|------|---------|
| events | 30 days or 5 GB, whichever first; oldest deleted first |
| alerts | 180 days |
| audit | 365 days, never below 90 |
| labeled events | kept while referenced by a dataset |
| raw capture refs | 24 hours |

Retention deletion is a system job, logged as an `agent` event.

## 6. Errors

`NOT_FOUND` · `TOO_LARGE` · `NAMESPACE_FORBIDDEN` · `CORRUPT` · `DISK_FULL`
· `LOCKED`

On `DISK_FULL` the Agent keeps running, stops writing events, raises an
`ACT NOW` alert, and continues live streaming to clients.

## 7. Changes
- **1.1.0** (rebuild, additive): logical store `destinations` for
  `known-destinations-cache` — one record per remote destination with
  first/last seen, times seen, bytes, geo, ASN, domains, programs, verdict and
  optional `route` (D-045). Indexed by `ip`, `last_seen`, `verdict`. Retention
  `enrichment.destinations.max_age_days` (default 90).
