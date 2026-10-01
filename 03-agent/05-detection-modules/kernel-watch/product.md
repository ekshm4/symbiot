# Product Spec: Kernel Watch (system-call monitoring)

**Section:** 03-agent/05-detection-modules · **Spec:** kernel-watch
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Interpret sensitive system calls and process events into meaningful security events — root commands, privilege changes, kernel module loads, debugging of other programs, abnormal crashes — with no auditd.

## Problem
Raw syscalls are unreadable; these specific patterns are the classic signs of privilege abuse and tampering.

## Goals
- Root command tracking
- Privilege change detection
- Kernel module load/unload
- ptrace / memory access of other processes
- Abnormal termination
- Promiscuous NIC
- New eBPF programs by other processes

## Non-goals
- auditd integration (explicitly replaced)
- Blocking calls

## Behavior
1. Every `process/start` with uid 0 from an interactive session (has a TTY or parent is a shell) emits `iam/admin` tagged `root_command` with the command line (redacted).
2. A successful setuid/setresuid/capset that raises privileges of a non-root process to root or adds CAP_SYS_ADMIN emits `iam/change` tagged `privilege_gain`; transitions via sudo/su/pkexec/doas are tagged `expected_elevation`.
3. init_module/finit_module/delete_module emit `syscall/admin` tagged `kmod_load`/`kmod_unload` with the module name.
4. ptrace(ATTACH/SEIZE) or process_vm_readv/writev on another user's or root's process emits `syscall/info` tagged `cross_process_access` with both processes; debuggers attaching to own children are tagged `debug_own_child` (FYI).
5. A process ending with SIGSEGV, SIGBUS, SIGILL or SIGABRT emits `process/end` tagged `abnormal_exit`; more than 5 in 1 min from the same executable raises a correlation rule.
6. Promiscuous-mode device events are re-emitted as `device/access` tagged `sniffing` with the process that set the flag when known.
7. A `bpf(BPF_PROG_LOAD)` by any process other than symbiotd emits `syscall/admin` tagged `foreign_bpf`.
8. memfd_create followed by execve of that memfd (fileless execution) emits `process/start` tagged `fileless_exec`.
9. Built-in rules cover each tag with severities: privilege_gain 4, kmod_load (unsigned or outside package) 4, cross_process_access 3, fileless_exec 4, foreign_bpf 3, sniffing 3, root_command 1.

## Plain-language layer
- "A program got admin powers without using sudo. That's unusual and can be an attack."
- "A program is reading another program's memory. Debuggers do this; so does malware stealing passwords."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `kernel_watch.list_recent` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `kernel_watch.get_watch_set` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `iam/admin` | root commands |
| `iam/change` | privilege gain |
| `syscall/admin` | kmod, foreign bpf |
| `syscall/info` | cross-process access |
| `process/end` | abnormal exit |
| `device/access` | sniffing |

## Config
Under `[modules.kernel_watch]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `root_commands.enabled` | bool | `true` | — |
| `abnormal_exit.threshold_per_min` | int | `5` | 1–1000 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
