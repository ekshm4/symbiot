# Section: 03-agent/01-runtime

**Formerly:** `agent/01-runtime` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
The body of `symbiotd`: starts safely as a privileged service, loads modules, holds config and encrypted storage, protects itself, and reports health. Every other Agent section plugs into it through the internal interfaces.

## Owns
- `crates/symbiotd/ (binary entry point)`
- `crates/symbiot-runtime/`
- `packaging/systemd/symbiotd.service (unit file content only; packaging is 03-agent/13)`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/storage-api.md` | 1.0.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-004, D-015 (Proposed), D-032 (Proposed), D-036

## Mocks used for standalone testing
- `crates/symbiot-testkit` fakes: FakeEventSink, FakeActionService, FakeAuditLog
- `00-foundation/mocks/mock-module-host.md` (to host dummy modules)

## Specs in this section (build order)
1. `process-and-privileges/` — Start `symbiotd` as a single, correctly privileged system service that checks the kernel, holds only the capabilities it needs, and shuts down cleanly.
2. `module-loader/` — Host every Agent module: register, init, start, stop, route events to them, expose their tools, and isolate their failures.
3. `config-system/` — Load, validate, change and watch `symbiotd.toml`, giving every module its own validated section and auditing every change.
4. `encrypted-storage/` — Provide the encrypted database and blob store behind `storage-api.md`, with migrations, retention and safe behavior when the disk is full.
5. `self-protection/` — Detect and report attempts to tamper with Symbiot itself: stopping it, editing its files, attaching debuggers or removing its probes.
6. `health-and-metrics/` — Report the Agent's own health and performance: capture state, module health, event rates, drops, latency, CPU and memory.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `system.modules` | read | module-loader |
| `system.set_module_enabled` | write | module-loader |
| `config.get` | read | config-system |
| `config.set` | write | config-system |
| `storage.stats` | read | encrypted-storage |
| `system.status` | read | health-and-metrics |
| `capture.pause` | write | health-and-metrics |
| `capture.resume` | write | health-and-metrics |

## Section budget
Runtime overhead (excluding modules): < 0.3% of one core idle, < 25 MB RSS, startup to ready < 2 s on a Raspberry Pi 4.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Agent starts, runs 24 h with 3 dummy modules, and stops cleanly in < 5 s (soak test)
- [ ] A module that panics does not take down the Agent
- [ ] Storage survives `kill -9` without corruption (crash test)

## Do not touch
- Other sections' crates
- The module registry list contents (only integration adds real modules)
- Contracts (request changes via planning agent)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
