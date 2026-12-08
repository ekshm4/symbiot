# Tech Spec: Health and Metrics

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Implements `StatusService`; aggregates counters exposed by pipeline and capture through a shared `MetricsRegistry` handle passed at startup.

## Target layout
- `crates/symbiot-runtime/src/status/mod.rs` — `StatusServiceImpl`
- `crates/symbiot-runtime/src/status/metrics.rs` — lock-free counters + HDR histograms per capability
- `crates/symbiot-runtime/src/status/pause.rs` — global pause flag (`AtomicBool`) read by EventSink wrapper

## Proposed changes
### 1. Metrics registry
Counters/histograms keyed by name; snapshot API.

### 2. Status aggregation
Assemble `AgentStatus` from registry, module host, kill switch state getter.

### 3. Pause gate
Wrapper around `EventSink` dropping (not counting as loss) while paused.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `status_fields_complete` | unit |
| 2 | `pause_resume` | unit |
| 3 | `pause_notifies` | unit |
| 4 | `resource_sampling` | unit |
| 5 | `over_budget_event` | unit |

## Rollout / migration
None — new code, no existing data or users.
