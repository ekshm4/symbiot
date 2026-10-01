# Tech Spec: Known-Destinations Cache

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
A consumer of the pipeline's own event stream, placed after enrichment so it sees geo, ASN, IOC and first-seen tags. Owned by the pipeline because the Globe, rules and the rollup all read it and it must be consistent with alert state.

## Target layout
- `crates/symbiot-pipeline/src/destinations/mod.rs` — `DestinationCache::upsert(&Event)`, `verdict_for(ip)`, subscription publisher
- `crates/symbiot-pipeline/src/destinations/store.rs` — persistence in the `destinations` logical store (storage-api 1.1.0), eviction and retention
- `crates/symbiot-pipeline/src/destinations/verdict.rs` — `compute_verdict(record, open_alerts, ioc_hits) -> Verdict`, human override handling
- `crates/symbiot-pipeline/src/tools/destinations.rs` — tool descriptors and handlers for `destinations.*`

## Proposed changes
### 1. Record model and upsert
In-memory map with write-behind to the store every 5 s; SNI/DNS join window of 5 minutes per process.

### 2. Verdict engine
Subscribes to `AlertStore` changes; recomputes affected records; applies human overrides and re-open rule.

### 3. Retention and eviction
Hourly job shared with storage retention; LRU of `ok` records beyond the cap.

### 4. Tools and live channel
Register tools with the ToolRouter; publish throttled updates on the `destinations` channel.

## Data and contracts
Adds `DestinationRecord` and `Verdict` to `crates/symbiot-contracts` (tool result types) and the `destinations` logical store to `storage-api.md` 1.1.0 (additive).

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `upsert_fields_complete` | unit |
| 2 | `private_ranges_grouped` | unit |
| 3 | `verdict_rules` | unit |
| 4 | `human_override_and_reopen` | unit |
| 5 | `persist_and_retention` | unit |
| 6 | `eviction_protects_flagged` | unit |
| 7 | `list_and_get_tools` | unit |
| 8 | `live_updates_throttled` | unit |
| 9 | `verdict_change_event` | unit |
| 10 | `latency_and_no_network` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
