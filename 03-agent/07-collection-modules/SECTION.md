# Section: 03-agent/07-collection-modules

**Formerly:** `agent/07-collection-modules` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Four modules that collect what capture can't see directly: Log Stream (system and app logs), Container Watch (Docker), Cron Watch (scheduled tasks) and Health Probes (disk, memory, load).

## Owns
- `crates/modules/log_stream/`
- `crates/modules/container_watch/`
- `crates/modules/cron_watch/`
- `crates/modules/health_probes/`
- `crates/modules/cloud/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/rule-format.md` | 1.0.0 |
| `00-foundation/contracts/tool-schema.md` | 1.0.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-037 (Proposed); D-047 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md`
- Sample logs in `tools/fixtures/logs/` (sshd, sudo, kernel, nginx)
- Fake Docker API server (from `tools/fixtures/docker/`, recorded event streams)
- Fixture crontabs

## Specs in this section (build order)
1. `log-stream/` — Read journald, syslog files and chosen application logs live, parse known formats into fields, and turn them into events — e.g.
2. `container-watch/` — Follow Docker's event stream for container creation, starts, exec sessions and network changes, keep a container/image inventory, and provide cleanup tools.
3. `cron-watch/` — Watch cron tables and systemd timers, show exactly what changed, and record every scheduled run — so persistence tricks surface immediately.
4. `health-probes/` — Measure disk space, inode use, memory, swap, load and temperatures on a schedule, and warn before the machine runs out of something.
5. `cloud-integrations/` — Opt-in read-only audit logs from AWS, Azure, Google Cloud, Microsoft 365 and GitHub (D-047, Proposed). *(new in the rebuild)*

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `log_stream.list_sources` | read | log-stream |
| `log_stream.add_file` | write | log-stream |
| `log_stream.remove_file` | write | log-stream |
| `log_stream.test_decoder` | read | log-stream |
| `container_watch.list_containers` | read | container-watch |
| `container_watch.list_images` | read | container-watch |
| `container_watch.remove_images` | destructive | container-watch |
| `cron_watch.list_entries` | read | cron-watch |
| `cron_watch.get_history` | read | cron-watch |
| `health_probes.disk_usage` | read | health-probes |
| `health_probes.snapshot` | read | health-probes |
| `cloud.list_sources` | read | cloud-integrations |
| `cloud.test_source` | read | cloud-integrations |
| `cloud.enable_source` | write | cloud-integrations |
| `cloud.disable_source` | write | cloud-integrations |

## Section budget
Log Stream: < 1% of one core at 1,000 lines/s; others < 0.2% average; zero when disabled.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Each module passes on mock-module-host
- [ ] The prototype command examples map to working tool calls (`symbiot watch docker …`, `symbiot watch cron …`)
- [ ] The `docker_cleanup` fixture plan can be executed with this section's tools against the fake Docker API
- [ ] With no source enabled the module makes no network request (verified in the CI VM)

## Do not touch
- Capture and pipeline internals
- Other modules

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
