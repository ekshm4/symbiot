# Product Spec: Container Watch (Docker)

**Section:** 03-agent/07-collection-modules · **Spec:** container-watch
**Contracts:** module-interface@1.1.0, event-schema@1.0.0, rule-format@1.0.0
**Decisions:** —

## Summary
Follow Docker's event stream for container creation, starts, exec sessions and network changes, keep a container/image inventory, and provide cleanup tools.

## Problem
Containers run code that's easy to miss; the prototype's Docker component and cleanup plan need this.

## Goals
- Docker events stream
- Container/image inventory
- Exec-into-container detection
- Image cleanup tools (for plans)

## Non-goals
- Podman (later)
- Kubernetes
- Image vulnerability scanning

## Behavior
1. When `/var/run/docker.sock` exists, the module subscribes to Docker events (`create, start, die, exec_create, exec_start, network connect`) and emits `container/*` events with id, name, image.
2. If the socket is missing, the module is `Degraded` with reason "Docker not found" and retries every 60 s.
3. `exec_start` into a running container emits `container/change` tagged `exec` with the command (redacted); rule → WATCH (prototype: "container spawns + exec + outbound are the highest-signal events").
4. A privileged container start or a container mounting `/`, `/etc` or the Docker socket is tagged `privileged` → WATCH.
5. `container_watch.list_images {unused_days}` returns images not used by any container for ≥ N days with sizes.
6. `container_watch.remove_images {ids}` (destructive, irreversible) removes exactly the given images and returns bytes freed; it refuses images in use.
7. The module never modifies containers except via `remove_images`.

## Plain-language layer
- Plan step: "delete 6 images — frees 4.2 GB"
- "Someone opened a shell inside the container <name>."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `container_watch.list_containers` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `container_watch.list_images` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |
| `container_watch.remove_images` | destructive | no | human, remote_human, operator |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `container/start|end|change|info` | docker events |

## Config
Under `[modules.container_watch]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `socket` | path | `/var/run/docker.sock` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
