# Section: 02-backend/01-agent-connections

**Formerly:** part of `app/02-connection-manager` (split in the rebuild; the screens moved to `01-frontend/02-connections-ui`). The pre-split brief is kept in `00-foundation/archive/02-connection-manager-SECTION-before-split.md`.

## Purpose
The App's Rust-side connection to every Symbiot Agent: the JSON-RPC client over the local Unix socket or paired mTLS, pairing with remote machines, and the TypeScript `AgentClient` facade every screen uses. Keys live in the OS keyring, never in the webview.

## Owns
- `app/src-tauri/src/agents/ (Rust clients, TLS, keyring)`
- `app/src/services/agent-client/ (TypeScript facade over Tauri IPC)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/app-agent-protocol.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/auth-and-pairing.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-005, D-018, D-023 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-agent.md` (local socket and TCP test mode, fault injection)
- `app/src/testkit`

## Specs in this section (build order)
1. `agent-client/` — The Rust-side JSON-RPC client for each Agent connection and the TypeScript `AgentClient` facade the whole App uses.
2. `agent-discovery-and-pairing/` — Detect the local Agent automatically, and add remote machines by entering the address and one-time code shown by `symbiot pair`.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `system.hello` | agent-client |
| `tools.call / events.query / alerts.query / actions.*` | agent-client |
| `events|alerts|actions.subscribe` | agent-client |
| `pairing.exchange (pre-auth)` | agent-discovery-and-pairing |

## Provides (services / exports for other sections)
- `AgentClient` (agent-client)
- Connection registry consumed by `01-frontend/02-connections-ui` (project-switcher builds `AgentDirectory` on it)

## Section budget
Connect to local Agent < 200 ms; reconnect within backoff schedule; ≤ 1% CPU with 3 Agents streaming 1,000 events/s total to the UI.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Runs standalone against `mock-agent` (local socket and TCP/mTLS test mode)
- [ ] No key, token or pairing secret ever crosses Tauri IPC into the webview (IPC payload audit test)
- [ ] Three mock-agents (local, 'pi', 'vps') connect simultaneously

## Do not touch
- Views that consume the data (`01-frontend/*`)
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
