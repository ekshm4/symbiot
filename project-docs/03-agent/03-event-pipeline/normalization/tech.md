# Tech Spec: Normalization

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `EventStore` (with enrichment and rules hooks between normalize and publish).

## Target layout
- `crates/symbiot-pipeline/src/normalize.rs` — validation + envelope
- `crates/symbiot-pipeline/src/store/events.rs` — SQLCipher tables, indexes from storage-api §4, batch writer, migrations
- `crates/symbiot-pipeline/src/store/query.rs` — Condition → SQL (parameterized) with cursor pagination
- `crates/symbiot-pipeline/src/publish.rs` — subscription registry, bounded drop-oldest channels

## Proposed changes
### 1. Validator
Generated JSON Schema + fast-path Rust checks.

### 2. Storage schema
`events` table: id, ts, category, type, module, indexed columns + JSON body.

### 3. Query translator
Only indexed fields in WHERE; others post-filtered with limit safety.

### 4. Publisher
Condition-compiled subscriptions.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `reject_invalid` | unit |
| 2 | `envelope_filled` | unit |
| 3 | `unknown_category_rejected` | unit |
| 4 | `safety_net_redaction` | unit |
| 5 | `size_cap` | unit |
| 6 | `batched_write_visibility` | unit |
| 7 | `publish_after_enrich` | unit |
| — | `query_1m_events_under_300ms` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
