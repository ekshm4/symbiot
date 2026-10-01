# Tech Spec: Event Subscriptions

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Wraps `EventStore::subscribe`, `AlertStore::subscribe`, `ActionService::subscribe` into per-connection pushers.

## Target layout
- `crates/symbiot-toolapi/src/subs.rs` — subscription manager + batcher

## Proposed changes
### 1. Manager
—

### 2. Batcher + drop accounting
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `subscribe_batches` | unit |
| 2 | `drop_oldest_with_count` | unit |
| 3 | `subscription_limit` | unit |
| 4 | `status_push` | unit |
| 5 | `resume_by_sequence` | unit |
| 6 | `cleanup` | unit |
| — | `fanout_5000eps_5_clients` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
