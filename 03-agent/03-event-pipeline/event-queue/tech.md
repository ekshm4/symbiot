# Tech Spec: Event Queue

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Front door of the pipeline. Three lock-free MPSC queues (one per priority) drained by the normalizer task.

## Target layout
- `crates/symbiot-pipeline/src/queue/mod.rs` — `EventSinkImpl`, priority classification
- `crates/symbiot-pipeline/src/queue/bucket.rs` — leaky bucket
- `crates/symbiot-pipeline/src/queue/accounting.rs` — drop counters, periodic report

## Proposed changes
### 1. Classifier
Static category→priority table.

### 2. Queues
`crossbeam` ArrayQueue per class, capacity split 50/30/20 with borrowing.

### 3. Reporter
10 s ticker emitting shedding summaries.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `emit_nonblocking` | benchmark |
| 2 | `queue_bounded` | unit |
| 3 | `leaky_bucket` | unit |
| 4 | `priority_shedding` | unit |
| 5 | `drop_report` | unit |
| 6 | `paused_not_counted` | unit |
| — | `flood_fixture_no_p0_loss` | integration |

## Rollout / migration
None — new code, no existing data or users.
