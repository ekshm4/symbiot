# Section: 01-frontend/02-connections-ui

**Formerly:** part of `app/02-connection-manager` (split in the rebuild; the Rust clients moved to `02-backend/01-agent-connections`). The pre-split brief is kept in `00-foundation/archive/02-connection-manager-SECTION-before-split.md`.

## Purpose
The screens for the machines Symbiot watches: switch between projects ("this machine", "raspberry pi", "4 VPS"), see every connection's health at a glance, and manage which Apps and devices are paired with an Agent.

## Owns
- `app/src/features/connections/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/app-agent-protocol.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/auth-and-pairing.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-005, D-018, D-023 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-agent.md` (local socket and TCP test mode, fault injection)
- `app/src/testkit` (fake `AgentDirectory` / `AgentClient`)

## Specs in this section (build order)
1. `project-switcher/` — Group Agents into projects ("this machine · 6 nodes", "raspberry pi · 3 nodes", "4 VPS · orchestrated") and switch the whole App to a project or a single machine.
2. `connection-health/` — Watch every connection, reconnect with backoff, show clear offline states, and measure round-trip latency.
3. `paired-devices-ui/` — See every App and client paired with each Agent, when it last connected and what it may do, and revoke access in one step.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `system.ping` | connection-health |
| `pairing.list_clients` | paired-devices-ui |
| `pairing.revoke_client` | paired-devices-ui |

## Provides (services / exports for other sections)
- `AgentDirectory` (list, active, onChange) (project-switcher)

## Section budget
Project switch re-renders every mounted view within 300 ms; health indicators update at most once per second.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Three mock-agents (local, 'pi', 'vps') appear as projects and switch correctly
- [ ] Killing a mock-agent shows OFFLINE within 5 s and recovers automatically
- [ ] Revoking a paired client closes its session in `mock-agent` within 2 s

## Do not touch
- The Rust clients, TLS and keyring code (`02-backend/01-agent-connections`)
- Agent code

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
