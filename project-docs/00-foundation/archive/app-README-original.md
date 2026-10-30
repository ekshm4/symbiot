# Symbiot App (Tauri + React) — Documentation, Batch 3

The cockpit: connects to one or more Symbiot Agents, shows everything in plain
language with full technical depth, hosts the AI layer (Copilot, Operator,
Explain), the terminal and coding agent, the canvas and the visual views.
Every section is independent: it ships a `FeatureModule` and meets other
sections only through `00-foundation/contracts/app-feature-interface.md`.

| Section | Specs | Purpose |
|---------|------:|---------|
| `01-ui-shell` | 6 | The frame of the App |
| `02-connection-manager` | 4 | Connect the App to one or more Symbiot Agents — this machine over the local socket, a Pi or VPS over paired mTLS — keep those connections healthy, and let the user switch between projects |
| `03-user-layer` | 6 | Where people meet what Symbiot found |
| `04-action-confirm-ui` | 3 | The human side of PLAN → CONFIRM → EXECUTE |
| `05-ai-layer` | 11 | All AI in Symbiot |
| `06-coding-agent` | 7 | A Warp-style terminal and a Claude-Code-style coding agent inside the cockpit |
| `07-canvas-builder` | 5 | The prototype's canvas |
| `08-feature-views` | 6 | The screens for the Agent's feature areas |
| `09-visual-views` | 4 | The views that make Symbiot feel like a cockpit |
| **Total** | **52** | |

## How each folder is organised
- `SECTION.md` — brief for the build agent (owned paths, contracts, mocks, build order, Agent tools called, services provided, acceptance, do-not-touch)
- `<spec>/product.md` — behavior, plain-language strings, tools called, services used, palette commands, settings, components and states to design
- `<spec>/tech.md` — greenfield plan with target files, units and one named test per behavior

## Suggested build order (parallel after 00-foundation mocks + `app/src/contracts` + `app/src/testkit`)
1. `01-ui-shell` and `02-connection-manager` first (everything mounts in the shell and talks through AgentClient)
2. `04-action-confirm-ui` and `05-ai-layer` (services other views use; others use fakes meanwhile)
3. Views in any order: `03`, `06`, `07`, `08`, `09`

## Before handoff
- Sections list Proposed decisions they rely on; those must be Accepted first.
- Changes made to `00-foundation` during Batch 3 are listed in `00-foundation/CHANGES-batch3.md`.
