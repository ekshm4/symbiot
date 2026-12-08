# Backend — the App's Rust side

The Rust side of the Tauri App, running with the user's normal privileges: connections to Agents, the AI engine, the coding runtime and the App's own local data. The webview never holds keys or secrets.

| Section | Specs | New | Behaviors | Purpose |
|---|--:|--:|--:|---|
| `01-agent-connections` | 2 | — | 13 | The App's Rust-side connection to every Symbiot Agent: the JSON-RPC client over the local Unix socket or paired mTLS, pairing with remote machines, and the TypeScript… |
| `02-ai-engine` | 10 | — | 55 | All AI logic in Symbiot, on the App's Rust side: connect any local or cloud model (several at once), route each job to the right model, guard privacy, defend against… |
| `03-coding-runtime` | 4 | — | 21 | The Claude-Code-style coding agent's engine on the App's Rust side: workspaces with protected paths, the plan → edit → test → report loop and its tools, a bubblewrap… |
| `04-local-app-data` | 2 | 2 | 12 | Everything the App keeps on disk for itself, on the App's Rust side: the local library of saved commands and notebooks (Symbiot's local-only replacement for Warp… |
| **Total** | **18** | **2** | **101** | |

## In this folder
- `<nn>-<section>/SECTION.md` — the brief a build agent starts from (owned paths, contracts, mocks, build order, tools, acceptance, do-not-touch).
- `<nn>-<section>/<spec>/product.md` — what and why: numbered testable behavior, plain-language strings, tools, states.
- `<nn>-<section>/<spec>/tech.md` — greenfield plan: target files, units, one named test per behavior.

Sections depend only on `00-foundation` contracts and mocks, never on each other's code (P10).
