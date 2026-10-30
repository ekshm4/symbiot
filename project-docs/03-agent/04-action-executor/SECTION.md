# Section: 03-agent/04-action-executor

**Formerly:** `agent/04-action-executor` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The only place where anything changes on a machine: validates plans, applies execution profiles and actor permissions, waits for human confirmation, runs steps in order, supports dry runs and undo, and writes a tamper-evident audit log.

## Owns
- `crates/symbiot-executor/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/operator-permissions.md` | 1.2.0 |
| `00-foundation/contracts/storage-api.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-016, D-017, D-018, D-030 (all Proposed), D-011

## Mocks used for standalone testing
- `crates/symbiot-testkit`: FakeToolRouter (scriptable tools with effects), FakeStore, FakeEventSink
- Fixture plan `docker_cleanup`

## Specs in this section (build order)
1. `plan-confirm-execute/` — Accept plan drafts from any actor, validate and gate every step, wait for human confirmation where required, and execute steps strictly in order.
2. `execution-profiles/` — Named permission scopes that map each action category to auto, confirm or denied — three built-in, plus custom ones cloned from them.
3. `destructive-actions/` — Guarantee destructive steps are always confirmed, keep a registry of how to undo each reversible step, and offer one-click undo.
4. `dry-run/` — Run a whole plan or a single tool in simulation: report exactly what would change, change nothing.
5. `audit-log/` — An append-only, hash-chained record of every tool call, plan change, confirmation, config change, pairing event and AI activity.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `actions.report` | read | plan-confirm-execute |
| `profiles.list` | read | execution-profiles |
| `profiles.set_active` | write | execution-profiles |
| `profiles.save` | write | execution-profiles |
| `profiles.delete` | write | execution-profiles |
| `actions.undo_step` | write | destructive-actions |
| `audit.query` | read | audit-log |
| `audit.verify` | read | audit-log |

## Section budget
Plan validation < 5 ms for 20 steps; executor idle cost ~0; audit append < 2 ms p99.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] The `docker_cleanup` fixture runs end-to-end against FakeToolRouter with exactly one confirmation (step 2)
- [ ] No path exists to execute a write/destructive tool without a plan (verified by a test enumerating all call paths)
- [ ] Audit chain verification detects a single modified record

## Do not touch
- Tool implementations (modules own them)
- Transport/auth (03-agent/12)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
