# Section: 03-agent/12-tool-api

**Formerly:** `agent/12-tool-api` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The one door into the Agent: serves the Tool API over the local socket and (after pairing) over mTLS, authenticates clients and identifies actors, publishes the tool registry, streams live events, and optionally exposes everything to external AI clients through an MCP bridge.

## Owns
- `crates/symbiot-toolapi/`
- `crates/symbiot-mcp/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/app-agent-protocol.md` | 1.0.0 |
| `00-foundation/contracts/auth-and-pairing.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-011, D-018, D-022, D-023 (Proposed)

## Mocks used for standalone testing
- `crates/symbiot-testkit`: all trait fakes (EventStore, AlertStore, ActionService, ToolRouter, AuditLog, ConfigService, StatusService)
- `00-foundation/mocks/mock-app-client.md` (script mode drives acceptance tests)

## Specs in this section (build order)
1. `local-socket-server/` — Serve the Tool API on `/run/symbiot/symbiotd.sock` to local users in the `symbiot` group, with JSON-RPC framing, handshake and method dispatch.
2. `remote-server/` — Serve the same Tool API to paired Apps over TCP with mutual TLS and pinned certificates, with roles and the remote-operator switch.
3. `pairing-and-auth/` — Pair a new App with this Agent using a one-time code shown by the CLI, store trusted client certificates with roles, and list or revoke them.
4. `tool-registry/` — Publish the full, actor-filtered list of tools with their schemas, validate every call's arguments, and export descriptors for fixtures and for MCP.
5. `event-subscriptions/` — Stream live events, alerts, plan updates and status to clients with filters, batching and back-pressure that never slows capture.
6. `mcp-bridge/` — Let external AI clients (any MCP-capable assistant) use Symbiot's tools through the Model Context Protocol, under exactly the same permissions as the built-in Operator.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `pairing.list_clients` | read | pairing-and-auth |
| `pairing.revoke_client` | write | pairing-and-auth |

## Section budget
1,000 tool calls/s on localhost with p99 < 10 ms for read tools; 20 concurrent clients; subscription fan-out of 5,000 events/s to 5 clients < 5% of one core.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] mock-app-client script suite passes against the server backed by fakes (local + remote)
- [ ] A viewer-role client cannot call any write tool (enumerated test)
- [ ] Fuzzing the JSON-RPC framing for 10M inputs finds no crash

## Do not touch
- Executor gating logic (call ActionService; never invoke write tools directly)
- Module tool implementations

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
