# Tech Spec: Health Probes

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `health_probes` via `sysinfo`/statvfs and `/sys/class/thermal`.

## Target layout
- `crates/modules/health_probes/src/lib.rs` — collectors + tools
- `crates/modules/health_probes/rules/health.yml` — rules

## Proposed changes
### 1. Collectors
—

### 2. Rules + tools
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `metrics_emitted` | unit |
| 2 | `threshold_rules` | unit |
| 3 | `disk_usage_tool` | unit |
| 4 | `metric_rate` | unit |

## Rollout / migration
None — new code, no existing data or users.
