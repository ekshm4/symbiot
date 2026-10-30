# Product Spec: Process and Privileges

**Section:** 03-agent/01-runtime · **Spec:** process-and-privileges
**Contracts:** agent-internal-interfaces@1.0.0, module-interface@1.1.0, config-schema@1.0.0
**Decisions:** D-015 (Proposed)

## Summary
Start `symbiotd` as a single, correctly privileged system service that checks the kernel, holds only the capabilities it needs, and shuts down cleanly.

## Problem
The Agent needs root-level powers (eBPF, fanotify, nftables) but every unnecessary power is attack surface. It must also refuse to run on unsupported kernels instead of half-working.

## Goals
- Single instance per machine
- Refuse unsupported kernels with a clear message
- Keep only a fixed capability set after startup
- Clean shutdown within 5 s

## Non-goals
- Packaging and installing the unit (03-agent/13)
- Running as a non-root user (not possible for v1 capture)
- Supporting kernels without BTF (D-015)

## Behavior
1. On start, the Agent takes an exclusive `flock` on `/run/symbiot/symbiotd.lock`; if held, it exits with code 3 and logs `another symbiotd is running`.
2. If the kernel is older than 5.15 or `/sys/kernel/btf/vmlinux` is missing, the Agent exits with code 4 and a one-line reason naming the requirement.
3. After module start, the process capability sets are reduced to exactly: CAP_BPF, CAP_PERFMON, CAP_SYS_ADMIN, CAP_NET_ADMIN, CAP_SYS_PTRACE, CAP_DAC_READ_SEARCH, CAP_KILL, CAP_SYS_RESOURCE, CAP_CHOWN, CAP_FOWNER.
4. Startup order is: lock → kernel check → config → storage → redactor → pipeline → executor → modules → tool API; each stage logs start and duration.
5. SIGTERM or SIGINT triggers shutdown in reverse order; the process exits 0 within 5 s, or force-exits with code 5 and logs which component hung.
6. SIGHUP reloads config via ConfigService without restart.
7. The Agent notifies systemd `READY=1` only after the tool API socket is listening, and sends `WATCHDOG=1` every half of `WatchdogSec`.
8. The Agent emits `agent/start` and `agent/end` events with version, kernel and uptime.

## Plain-language layer
- Error: "Symbiot needs Linux 5.15 or newer with BTF. This system has <version>. See the install guide for supported systems."
- Error: "Symbiot is already running on this machine."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `agent/start` | after all stages are ready |
| `agent/end` | on clean shutdown |

## Config
Under `[agent]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `agent.log_level` | string | `info` | error|warn|info|debug|trace |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Capability drop is verified at runtime by reading `/proc/self/status` and failing hard if extra capabilities remain. The binary never executes shell commands during startup.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
