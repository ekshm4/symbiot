# Tech Spec: eBPF Syscall Capture

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`raw_syscalls/sys_enter` + `sys_exit` tracepoints with an array map of enabled syscall numbers per arch (x86_64, aarch64 tables).

## Target layout
- `crates/symbiot-capture-ebpf/src/syscall.rs` — enter/exit programs, per-tid arg stash
- `crates/symbiot-capture/src/syscall/table.rs` — name↔number per arch, arg decoders
- `crates/symbiot-capture/src/syscall/mod.rs` — loader, config watch

## Proposed changes
### 1. Programs
Stash args on enter keyed by tid, emit on exit with return value.

### 2. Tables and decoders
Typed decoding (uid values, module names, ptrace request names, mount flags).

### 3. Runtime updates
Config watch → map update.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `default_syscall_set` | unit |
| 2 | `in_kernel_filter` | integration-root |
| 3 | `syscall_event_decoded` | unit |
| 4 | `runtime_syscall_set_update` | unit |
| 5 | `self_excluded` | unit |
| — | `overhead_under_1pct_compile_workload` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
