# Tech Spec: Performance Budget and Load Shedding

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Shared BPF helper for token buckets + a benchmark harness crate.

## Target layout
- `crates/symbiot-capture-ebpf/src/ratelimit.rs` — per-CPU token bucket helper
- `crates/symbiot-capture/src/budget.rs` — limit config, shed ordering, metrics export
- `benches/capture/` — workload generators: exec storm, connect storm, file churn, dns burst

## Proposed changes
### 1. Kernel limiter
Token refill from ktime.

### 2. Userspace priority
When the reader lags > 200 ms, lower-priority readers pause first.

### 3. Bench harness
Reproducible workloads + JSON results compared with thresholds.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `kernel_token_bucket` | integration-root |
| 2 | `default_limits` | unit |
| 3 | `shed_priority` | unit |
| 4 | `flood_recovery` | benchmark |
| 5 | `ci_budget_gate` | benchmark |
| 6 | `drops_in_status` | unit |

## Rollout / migration
None — new code, no existing data or users.
