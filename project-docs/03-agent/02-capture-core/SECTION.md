# Section: 03-agent/02-capture-core

**Formerly:** `agent/02-capture-core` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
See what the machine does as it happens: program starts and exits, network connections, DNS lookups, sensitive syscalls, file changes and device activity — using eBPF, fanotify and udev — and remove secrets before anything leaves the capture layer.

## Owns
- `crates/symbiot-capture/`
- `crates/symbiot-capture-ebpf/ (eBPF programs, built with aya-bpf)`
- `crates/symbiot-redact/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/agent-internal-interfaces.md` | 1.0.0 |
| `00-foundation/contracts/event-schema.md` | 1.0.0 |
| `00-foundation/contracts/module-interface.md` | 1.1.0 |
| `00-foundation/contracts/config-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`.

## Decisions relied on
D-006, D-015 (Proposed)

## Mocks used for standalone testing
- `crates/symbiot-testkit` FakeEventSink (records emitted events)
- Fixture replays in `tools/fixtures/` for userspace decoding tests
- CI VM with kernel 5.15 and 6.8 for `integration-root` tests

## Specs in this section (build order)
1. `ebpf-process/` — Capture every program start, exit and fork live, with parent, user, arguments (redacted) and lineage.
2. `ebpf-network/` — Capture every TCP connection, TCP accept and UDP flow with the owning process, as it happens.
3. `ebpf-dns/` — Capture every DNS question and answer with the program that asked, including queries sent to the local systemd-resolved stub.
4. `ebpf-syscall/` — Watch a small, configurable set of security-relevant system calls in the kernel, replacing auditd.
5. `ebpf-file/` — Report file creation, modification, deletion, rename, permission changes and sensitive reads on watched paths, live and with the program responsible.
6. `device-events/` — Report devices being plugged in or removed (USB, network cards, disks) and programs opening the camera or microphone devices.
7. `redaction/` — Remove secrets from every event, text and JSON value before it is stored, displayed or sent anywhere — implementing the shared `Redactor`.
8. `performance-budget/` — Define, measure and enforce the capture layer's CPU, memory and latency limits, and shed load safely under floods.

## Tools exposed
None.

## Section budget
Whole capture layer on a 4-core laptop under normal desktop use: < 1.5% of one core average, < 40 MB RSS, kernel→userspace latency p50 < 1 ms, p99 < 20 ms. Raspberry Pi 4: < 4% of one core average.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] All capture sources run together on kernel 5.15 and 6.8 in CI for 1 h with no verifier failures
- [ ] The `flood` fixture load does not stall the machine (capture sheds, never blocks the kernel)
- [ ] No secret from the redaction test corpus appears in any emitted event

## Do not touch
- Pipeline logic (normalization/enrichment is 03-agent/03 — capture emits schema-valid events with only the fields it observes)
- Firewall or blocking (03-agent/08)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
