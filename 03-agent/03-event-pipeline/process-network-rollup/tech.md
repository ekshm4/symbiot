# Tech Spec: Process ↔ Network Rollup

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Sits next to the known-destinations cache and reads its verdicts; owned by the pipeline so every consumer sees the same numbers.

## Target layout
- `crates/symbiot-pipeline/src/rollup/mod.rs` — `ProcessRollup::on_event(&Event)`, `snapshot(filter) -> Vec<Rollup>`
- `crates/symbiot-pipeline/src/rollup/window.rs` — sliding window and exited-process folding
- `crates/symbiot-pipeline/src/tools/network.rs` — `network.process_rollup`, `network.process_destinations`

## Proposed changes
### 1. Counters
Update on `network/connection` start/end; join verdicts from `DestinationCache`.

### 2. Windowing and folding
Keep exited entries for the configured time, then fold.

### 3. Tools and channel
Tool descriptors and a throttled `rollup` channel.

## Data and contracts
Adds `ProcessRollup` to `crates/symbiot-contracts` as a tool result type; no event-schema change.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `counts_per_process_and_exe` | unit |
| 2 | `exited_fold` | unit |
| 3 | `verdict_line` | unit |
| 4 | `rollup_tools` | unit |
| 5 | `channel_throttle` | unit |
| 6 | `bounded_memory` | unit |
| 7 | `self_processes_marked` | unit |

## Rollout / migration
None — new code, no existing data or users.
