# Frontend — the App's screens

The React screens of the Symbiot App (Tauri webview). They never touch the OS; every Agent capability goes through `AgentClient` and every change through `ActionUI`. Start with `DESIGN-BRIEF.md` for the visual system.

| Section | Specs | New | Behaviors | Purpose |
|---|--:|--:|--:|---|
| `01-ui-shell` | 7 | 1 | 45 | The frame of the App: a custom Warp-style window with its own title bar, tabs and view navigation, a command palette that can run anything, the status bar (capture,… |
| `02-connections-ui` | 3 | 1 | 16 | The screens for the machines Symbiot watches: switch between projects ("this machine", "raspberry pi", "4 VPS"), see every connection's health at a glance, and manage… |
| `03-user-layer` | 6 | — | 34 | Where people meet what Symbiot found: alert cards that say what happened, why it matters and what to do; risk labels; a technical details view that hides nothing; the… |
| `04-action-confirm-ui` | 3 | — | 19 | The human side of PLAN → CONFIRM → EXECUTE: shows every plan (from you, Copilot, Operator, rules or remote), makes each step's risk and reversibility obvious,… |
| `05-ai-ui` | 3 | — | 17 | The screens for Symbiot's AI: add, test and remove models, choose which model does which job, set cloud permissions, and watch everything every AI role is doing —… |
| `06-terminal-and-coding-ui` | 4 | 1 | 24 | The Warp-style terminal the user sees: command blocks with exit codes and timings, plain English routed to the AI, code changes shown as diffs with one-click undo,… |
| `07-canvas-builder` | 5 | — | 22 | The prototype's canvas: a live node graph of what the machine is made of (System, My App, Chrome, Video Call, Shell, Audio Out …), a palette to add components… |
| `08-feature-views` | 10 | 4 | 65 | The screens for the Agent's feature areas: Privacy (header policies with rewrite preview), Traffic (deep inspection table and request detail), Media (video and audio… |
| `09-visual-views` | 5 | 1 | 33 | The views that make Symbiot feel like a cockpit: the Globe (live traffic geolocated locally), the Services tree (process hierarchy with anomaly flags and quarantine),… |
| `10-module-detail-views` | 10 | 10 | 53 | One detail screen per detection, collection and response module — file changes, malware and rootkit results, kernel activity, suspicious lookups, threat lists,… |
| `11-settings` | 4 | 4 | 20 | Settings screens that change how much Symbiot may do and what leaves the machine: execution profiles, storage and retention, route probing, and cloud sources. Every… |
| **Total** | **60** | **22** | **348** | |

## In this folder
- `DESIGN-BRIEF.md` — the full Claude Design prompt for every screen (tiers 0–8).
- `<nn>-<section>/SECTION.md` — the brief a build agent starts from (owned paths, contracts, mocks, build order, tools, acceptance, do-not-touch).
- `<nn>-<section>/<spec>/product.md` — what and why: numbered testable behavior, plain-language strings, tools, states.
- `<nn>-<section>/<spec>/tech.md` — greenfield plan: target files, units, one named test per behavior.

Sections depend only on `00-foundation` contracts and mocks, never on each other's code (P10).
