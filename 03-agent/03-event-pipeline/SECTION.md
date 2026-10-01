# Section: 03-agent/03-event-pipeline

**Formerly:** `agent/03-event-pipeline` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Turn the raw flood of observations into trustworthy, enriched, stored events and alerts: queue safely, normalize, enrich (GeoIP, IOC, lineage, first-seen), store, run rules, tag MITRE techniques, and publish live streams.

## Owns
- `crates/symbiot-pipeline/`
- `crates/symbiot-rules/ (rule parser + evaluator, reusable by CLI for `rules validate`)`
- `data/mitre/ (bundled ATT&CK subset, generated)`
- `rules/builtin/core.yml`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.1.0 |
| `00-foundation/contracts/alert-schema.md` | 1.0.0 |
| `00-foundation/contracts/rule-format.md` | 1.0.0 |
| `00-foundation/contracts/storage-api.md` | 1.1.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-029 (Proposed), D-031 (Proposed), D-034 (Proposed), D-037 (Proposed); D-045 (Proposed)

## Mocks used for standalone testing
- `crates/symbiot-testkit`: FakeStore, FakeAuditLog, FakeRedactor
- Fixture streams: `quiet_day`, `sysupd_exfil`, `flood`, `dga_dns`

## Specs in this section (build order)
1. `event-queue/` — Accept events from every producer without ever blocking them, rate-limit with a leaky bucket, shed by priority, and account for every drop.
2. `normalization/` — Validate every event against `event-schema` v1, fill the envelope (id, sequence, ingested time, agent, host), apply a final redaction pass, and store it.
3. `enrichment/` — Add context the producer can't know: GeoIP and ASN for IPs, IOC and allow-list matches, private-network labels, and 'first seen' facts about programs, destinations and domains.
4. `rules-engine/` — Load, validate and evaluate every rule (built-in and user) against the event stream, with correlation windows, dedup and suppression, producing alerts and label candidates — one engine for everything.
5. `mitre-tagging/` — Ship an offline copy of MITRE ATT&CK technique and tactic names, validate IDs used in rules, and let views show readable names.
6. `known-destinations-cache/` — One record per remote destination: geo, owner, programs, times seen, verdict, human override. *(new in the rebuild)*
7. `process-network-rollup/` — Live per-program network rollup with a plain verdict line. *(new in the rebuild)*
8. `hop-path-routes/` — Opt-in route probing once per new destination; country chain and unusual-route signal (D-045, Proposed). *(new in the rebuild)*

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `lookups.list` | read | enrichment |
| `lookups.update` | write | enrichment |
| `geo.status` | read | enrichment |
| `rules.list` | read | rules-engine |
| `rules.get` | read | rules-engine |
| `rules.validate` | read | rules-engine |
| `rules.test` | read | rules-engine |
| `rules.save` | write | rules-engine |
| `rules.set_enabled` | write | rules-engine |
| `rules.delete` | destructive | rules-engine |
| `alerts.set_status` | write | rules-engine |
| `mitre.lookup` | read | mitre-tagging |
| `destinations.list` | read | known-destinations-cache |
| `destinations.get` | read | known-destinations-cache |
| `destinations.set_verdict` | write | known-destinations-cache |
| `network.process_rollup` | read | process-network-rollup |
| `network.process_destinations` | read | process-network-rollup |
| `routes.status` | read | hop-path-routes |
| `routes.get` | read | hop-path-routes |
| `routes.probe_now` | write | hop-path-routes |

## Section budget
At 5,000 events/s sustained: < 1 core-% per 1,000 events/s, end-to-end (emit → stored + rules evaluated) p99 < 100 ms, RSS < 60 MB with 500 rules loaded.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Replaying `sysupd_exfil` produces exactly the alert in `alert-schema.md` §3 (fields match, ids aside)
- [ ] Replaying `flood` loses no `process/start` events while shedding lower-priority ones
- [ ] All built-in rule files shipped by any section validate with `symbiot-rules`
- [ ] With `routes.enabled = false`, a full test run sends zero probe packets (packet capture in the CI VM)

## Do not touch
- Capture code (03-agent/02)
- Module-specific rule files (owned by their modules; this section only evaluates them)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
