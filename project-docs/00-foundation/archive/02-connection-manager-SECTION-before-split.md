# Section: app/02-connection-manager

## Purpose
Connect the App to one or more Symbiot Agents — this machine over the local socket, a Pi or VPS over paired mTLS — keep those connections healthy, and let the user switch between projects. Implements the `AgentDirectory`/`AgentClient` services every other section uses.

## Owns
- `app/src-tauri/src/agents/ (Rust clients, TLS, keyring)`
- `app/src/features/connections/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-shared/contracts/app-feature-interface.md` | 1.0.0 |
| `00-shared/contracts/app-agent-protocol.md` | 1.0.0 |
| `00-shared/contracts/tool-api.md` | 1.1.0 |
| `00-shared/contracts/auth-and-pairing.md` | 1.0.0 |

Plus always: `00-shared/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-005, D-018, D-023 (Proposed)

## Mocks used for standalone testing
- `00-shared/mocks/mock-agent.md` (local socket and TCP test mode, fault injection)
- `app/src/testkit`

## Specs in this section (build order)
1. `agent-client/` — The Rust-side JSON-RPC client for each Agent connection and the TypeScript `AgentClient` facade the whole App uses.
2. `agent-discovery-and-pairing/` — Detect the local Agent automatically, and add remote machines by entering the address and one-time code shown by `symbiot pair`.
3. `project-switcher/` — Group Agents into projects ("this machine · 6 nodes", "raspberry pi · 3 nodes", "4 VPS · orchestrated") and switch the whole App to a project or a single machine.
4. `connection-health/` — Watch every connection, reconnect with backoff, show clear offline states, and measure round-trip latency.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `system.hello` | agent-client |
| `tools.call / events.query / alerts.query / actions.*` | agent-client |
| `events|alerts|actions.subscribe` | agent-client |
| `pairing.exchange (pre-auth)` | agent-discovery-and-pairing |
| `system.ping` | connection-health |

## Provides (services / exports for other sections)
- `AgentClient` (agent-client)
- `AgentDirectory` (list, active, onChange) (project-switcher)

## Section budget
Connect to local Agent < 200 ms; reconnect within backoff schedule; ≤ 1% CPU with 3 Agents streaming 1,000 events/s total to the UI.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Three mock-agents (local, 'pi', 'vps') connect simultaneously and appear as projects
- [ ] Killing a mock-agent shows OFFLINE within 5 s and recovers automatically

## Do not touch
- Views that consume the data
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
