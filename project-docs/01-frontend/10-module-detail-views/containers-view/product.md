# Product Spec: Containers

**Section:** 01-frontend/10-module-detail-views · **Spec:** containers-view
**Contracts:** app-feature-interface@1.0.0, tool-api@1.1.0, event-schema@1.1.0
**Decisions:** —

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Summary
Docker at a glance: containers and their risk flags, exec sessions, recent container events, and safe cleanup of unused images.

## Problem
Container Watch keeps an inventory and a cleanup tool, but only its alerts and the prototype's plan reached the App.

## Goals
- Container list with flags
- Recent container events
- Unused images and cleanup plan

## Non-goals
- Starting, stopping or editing containers

## Behavior
1. `container_watch.list_containers` shows name, image, state, privileged flag, exec session count and networks.
2. Recent container events (create, start, exec, die) show exec commands redacted.
3. The images panel (`container_watch.list_images {unused_days}`) lists unused images with sizes and a total.
4. "Clean up" builds a plan with `container_watch.remove_images` (destructive) through ActionUI, e.g. "delete 6 images — frees 4.2 GB".
5. Without Docker: "Docker not found. Symbiot will keep checking every minute."

## Plain-language layer
- "delete 6 images — frees 4.2 GB"
- "Someone opened a shell inside the container <name>."

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
| Agent tool / method | Why |
|---|---|
| `container_watch.list_containers` | list |
| `container_watch.list_images` | images |
| `container_watch.remove_images` | via ActionUI |

## Services used
| Service | Use |
|---|---|
| `ActionUI` | cleanup plan |

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
| Palette command | Maps to |
|---|---|
| `Clean up unused Docker images` | container_watch.remove_images |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `DataTable`, `PlanView`, `Button`
- States to design: no docker, list, cleanup plan
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
