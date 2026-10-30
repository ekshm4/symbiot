# Section: 03-agent/05-detection-modules

**Formerly:** `agent/05-detection-modules` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Five modules that spot threats as they happen: File Watch (file integrity), Threat Scan (malware and rootkits), Kernel Watch (dangerous system calls), DNS Watch (malicious domains) and Threat Intel (known-bad IPs, domains and hashes). Each is independent and can be built by its own agent.

## Owns
- `crates/modules/file_watch/`
- `crates/modules/threat_scan/`
- `crates/modules/kernel_watch/`
- `crates/modules/dns_watch/`
- `crates/modules/threat_intel/`
- `each module's `rules/*.yml` inside its crate`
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
D-007, D-034 (Proposed), D-037 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md` (`symbiot-module-testkit` incl. FakeCaptureControl, FakeLookupService)
- Fixtures: `sysupd_exfil`, `dga_dns`, `quiet_day`

## Specs in this section (build order)
1. `file-watch/` — Watch important files and folders and report, live, when they are created, changed or deleted — with who did it, what changed and whether it matters.
2. `threat-scan/` — Check programs when they start and files on request against malware signatures and known-bad hashes, and run rootkit behavior checks.
3. `kernel-watch/` — Interpret sensitive system calls and process events into meaningful security events — root commands, privilege changes, kernel module loads, debugging of other programs, abnormal crashes — with no auditd.
4. `dns-watch/` — Spot dangerous domains in DNS lookups: machine-generated (DGA) names, look-alike (typosquat) domains, brand-new domains for a program, and regular 'beaconing' patterns.
5. `threat-intel/` — Keep local lists of known-bad IPs, domains, URLs and file hashes, imported from files or opt-in feeds, and flag any event that touches them.

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `file_watch.list_paths` | read | file-watch |
| `file_watch.add_path` | write | file-watch |
| `file_watch.remove_path` | write | file-watch |
| `file_watch.get_changes` | read | file-watch |
| `file_watch.baseline_scan` | read | file-watch |
| `file_watch.get_diff` | read | file-watch |
| `threat_scan.scan_path` | read | threat-scan |
| `threat_scan.scan_process` | read | threat-scan |
| `threat_scan.run_rootkit_check` | read | threat-scan |
| `threat_scan.list_engines` | read | threat-scan |
| `threat_scan.add_yara_rules` | write | threat-scan |
| `kernel_watch.list_recent` | read | kernel-watch |
| `kernel_watch.get_watch_set` | read | kernel-watch |
| `dns_watch.list_recent` | read | dns-watch |
| `dns_watch.explain_domain` | read | dns-watch |
| `dns_watch.allow_domain` | write | dns-watch |
| `threat_intel.list_feeds` | read | threat-intel |
| `threat_intel.import_list` | write | threat-intel |
| `threat_intel.update_feeds` | write | threat-intel |
| `threat_intel.remove_list` | write | threat-intel |
| `threat_intel.lookup` | read | threat-intel |

## Section budget
Each module: < 0.5% of one core average on a normal desktop, < 20 MB RSS (Threat Scan with YARA rules loaded: < 80 MB), zero cost when disabled.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] Each module passes its suite on mock-module-host with no root
- [ ] Each module's built-in rules validate with `symbiot-rules` and have at least one positive and one negative fixture test
- [ ] No module performs a write effect outside `call_tool`

## Do not touch
- Capture internals (use `CaptureControl` and subscriptions only)
- The rules engine (ship YAML rules; don't evaluate them yourself)
- Other modules' crates

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
