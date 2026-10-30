# Product Spec: Project Switcher

**Section:** 01-frontend/02-connections-ui · **Spec:** project-switcher
**Contracts:** app-feature-interface@1.0.0, app-agent-protocol@1.0.0, tool-api@1.1.0, auth-and-pairing@1.0.0
**Decisions:** —

## Summary
Group Agents into projects ("this machine · 6 nodes", "raspberry pi · 3 nodes", "4 VPS · orchestrated") and switch the whole App to a project or a single machine.

## Problem
The prototype's CONNECTED PROJECTS menu: one cockpit, several machines.

## Goals
- Projects of 1..n Agents
- Active project/agent
- Aggregated view option
- Per-project counts

## Non-goals
- Cross-agent orchestration of actions (one plan targets one Agent)

## Behavior
1. The switcher lists projects with name and summary (`<n> nodes` or `<n> machines`), each machine with state dot.
2. Selecting a machine makes it active for all views; selecting a project with several machines enables aggregated mode where lists merge items tagged by machine.
3. Plans always target exactly one Agent; in aggregated mode, action buttons ask which machine if ambiguous.
4. Projects can be created, renamed and have machines moved between them; stored in `agents.toml`.
5. The active selection persists across restarts.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
| Service | Use |
|---|---|
| `AgentDirectory` | implements |

## Provides to other sections
- `AgentDirectory` (list, active, onChange)

## Palette commands
| Palette command | Maps to |
|---|---|
| `Switch to <machine>` | setActive |

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `ProjectSwitcher`
- States to design: single, aggregated, machine offline in project
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
