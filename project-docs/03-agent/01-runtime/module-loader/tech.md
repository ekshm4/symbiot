# Tech Spec: Module Loader

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Core of `symbiot-runtime`. Implements `ToolRouter`; consumes `EventSink` (to emit its own events) and subscribes to the pipeline's post-normalization stream for routing.

## Target layout
- `crates/symbiot-runtime/src/modules/registry.rs` — `fn registry() -> Vec<Box<dyn Module>>` (empty list + test modules behind cfg(test))
- `crates/symbiot-runtime/src/modules/host.rs` — per-module state machine, supervisor tasks, panic catching (`catch_unwind` via task join errors)
- `crates/symbiot-runtime/src/modules/router.rs` — event fan-out with per-module bounded channels
- `crates/symbiot-runtime/src/modules/tool_router.rs` — `ToolRouter` impl, name index, actor filtering

## Proposed changes
### 1. Registry and host state machine
States Starting/Ok/Degraded/Failed/Stopped; transitions logged and emitted.

### 2. Supervision
Each module gets a `TaskSpawner` bound to a `CancellationToken`; join errors mark Failed.

### 3. Event routing
Compile each `EventFilter` once; fan-out loop with try_send + drop counters.

### 4. Tool router
Build index at start and on enable/disable; conflict detection; `invoke` dispatches to `Module::call_tool` with timeout from descriptor.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `failed_module_isolated` | unit |
| 2 | `panic_isolated` | unit |
| 3 | `disabled_module_zero_cost` | unit |
| 4 | `runtime_enable_disable` | unit |
| 5 | `event_routing_nonblocking` | unit |
| 6 | `tool_list_filtered` | unit |
| 7 | `tool_invoke_unavailable_module` | unit |
| 8 | `duplicate_tool_conflict` | unit |
| 9 | `system_modules_tool` | unit |
| — | `router_10k_eps_8_modules` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
