# Product Spec: Module Loader

**Section:** 03-agent/01-runtime · **Spec:** module-loader
**Contracts:** agent-internal-interfaces@1.0.0, module-interface@1.1.0, config-schema@1.0.0
**Decisions:** —

## Summary
Host every Agent module: register, init, start, stop, route events to them, expose their tools, and isolate their failures.

## Problem
Features are built by different agents as independent modules. Without one host that isolates them, one broken module could stop capture or the whole Agent.

## Goals
- One registry of modules
- Failure isolation per module
- Runtime enable/disable
- Event routing by subscription
- Implements `ToolRouter`

## Non-goals
- Dynamic loading of shared libraries (compiled-in only in v1)
- Deciding which modules exist (integration fills the registry)

## Behavior
1. Modules are initialized in registry order; a module whose `init` or `start` fails is marked `Failed` with its error and the Agent continues.
2. A panic inside any module task is caught; the module is marked `Failed`, its tasks are cancelled, and an `agent/error` event is emitted.
3. A module with `enabled = false` in config is never initialized and holds no tasks, probes or file handles.
4. `system.set_module_enabled` stops or starts a module at runtime without restarting the Agent.
5. Each event is delivered to every running module whose `subscribes` filter matches it; delivery to one module never blocks another (per-module bounded channel, 1,024 events, drop-oldest with a counter).
6. `ToolRouter::list` returns the union of core tools and running modules' tools, filtered by actor and role; tools of stopped modules are omitted.
7. `ToolRouter::invoke` on a tool of a disabled or failed module returns `MODULE_DISABLED` or `MODULE_FAILED`.
8. Two modules declaring the same tool name cause the second to fail init with `CONFLICT`.
9. `system.modules` returns id, name, version, enabled, health and dropped-event count for every registered module.

## Plain-language layer
- Module list shows "<Name> — running", "<Name> — off", or "<Name> — stopped working: <reason>".

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `system.modules` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `system.set_module_enabled` | write | yes | human, remote_human |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `agent/change` | module enabled/disabled |
| `agent/error` | module failed or panicked |

## Config
Under `[modules]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `modules.<id>.enabled` | bool | `manifest default_enabled` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Disabling a module is forbidden to AI actors (operator-permissions §2); the router enforces actor lists from each tool descriptor.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
