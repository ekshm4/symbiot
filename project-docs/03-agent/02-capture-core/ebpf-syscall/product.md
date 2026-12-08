# Product Spec: eBPF Syscall Capture

**Section:** 03-agent/02-capture-core · **Spec:** ebpf-syscall
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Watch a small, configurable set of security-relevant system calls in the kernel, replacing auditd.

## Problem
Privilege changes, module loading, debugging other processes and similar calls are classic attack steps; auditd is heavy and often absent.

## Goals
- Default watched set of high-signal syscalls
- In-kernel filtering by syscall number
- Arguments decoded per syscall

## Non-goals
- Tracing all syscalls
- Interpreting what the calls mean (Kernel Watch, 03-agent/05, does that)

## Behavior
1. By default the watched set is: setuid, setgid, setresuid, setresgid, capset, init_module, finit_module, delete_module, ptrace, process_vm_readv, process_vm_writev, bpf, mount, umount2, unshare, setns, kexec_load, reboot, memfd_create, chmod/fchmodat (only when setting setuid/setgid bits).
2. Only syscalls in the watched set leave the kernel; others are dropped in the BPF program before any ring-buffer write.
3. Each watched call produces `syscall/info` (or `syscall/admin` for module/kexec/reboot/bpf/mount) with name, number, decoded args (max 6, redacted), return value and process.
4. The watched set can be changed at runtime via config without reloading programs (BPF array map update).
5. Calls made by symbiotd itself are excluded.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `syscall/info` | watched call |
| `syscall/admin` | admin-class call |

## Config
Under `[capture.syscall]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.syscall.enabled` | bool | `true` | — |
| `capture.syscall.watch` | string[] | `(default set)` | names from the supported table only |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
