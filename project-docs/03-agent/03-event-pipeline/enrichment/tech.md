# Tech Spec: Enrichment

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `LookupService`. Runs between normalization and rules.

## Target layout
- `crates/symbiot-pipeline/src/enrich/geo.rs` — `maxminddb` readers, hot reload on file change
- `crates/symbiot-pipeline/src/enrich/lookups.rs` — list store (HashSet, CIDR trie, domain suffix trie), persisted in KV/blobs
- `crates/symbiot-pipeline/src/enrich/firstseen.rs` — scalable bloom filters with daily rotation

## Proposed changes
### 1. Geo
Reader + LRU cache 10k IPs.

### 2. Lookups
Typed lists with versioning.

### 3. First-seen
Keys: exe hash or path; (exe, dest ip/24); domain eTLD+1; country.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `geoip_local` | unit |
| 2 | `private_ip_label` | unit |
| 3 | `home_location_private` | unit |
| 4 | `lookup_lists_fast` | unit |
| 5 | `first_seen_tags` | unit |
| 6 | `enrich_latency` | benchmark |
| 7 | `lookup_update_atomic` | unit |

## Rollout / migration
None — new code, no existing data or users.
