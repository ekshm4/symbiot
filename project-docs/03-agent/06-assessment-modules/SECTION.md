# Section: 03-agent/06-assessment-modules

**Formerly:** `agent/06-assessment-modules` (the old ID still works as an alias; see `COVERAGE.md`)

## Purpose
Five modules that check how safe the machine is set up, not just what it does: Config Check (hardening policies), Vuln Check (known security holes in installed software), Secret Scan (exposed keys and passwords), Dependency Scan (vulnerable or fake project packages) and System Map (live inventory).

## Owns
- `crates/modules/config_check/`
- `crates/modules/vuln_check/`
- `crates/modules/secret_scan/`
- `crates/modules/dependency_scan/`
- `crates/modules/system_map/`
- `crates/symbiot-osv/ (shared OSV data reader used by vuln_check and dependency_scan)`
- `policies/builtin/ (Config Check policies written by us)`
- `crates/modules/compliance/`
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
D-007, D-027 (Proposed), D-034 (Proposed), D-037 (Proposed), D-040 (Proposed); D-046 (Proposed)

## Mocks used for standalone testing
- `00-foundation/mocks/mock-module-host.md`
- Fixture workspace `workspaces/demo-app/` (planted `.env`, vulnerable lockfile)
- Fake root filesystems under `tools/fixtures/fsroots/` (debian, ubuntu, arch) for inventory and config checks

## Specs in this section (build order)
1. `config-check/` — Run hardening policies against the machine's settings and report each check as passed, failed or not applicable, with a plain explanation and the fix.
2. `vuln-check/` — Match installed operating-system packages against an offline vulnerability database and explain which ones have known security holes and how to fix them.
3. `secret-scan/` — Find passwords, API keys and private keys that are exposed: in files, in `.env` files, in git history, readable by other users, or pushed to remotes.
4. `dependency-scan/` — Check project dependencies (npm, pip, cargo) for known vulnerabilities, malicious packages and look-alike names, and check a package before it's installed.
5. `system-map/` — Keep a live inventory of the machine — hardware, OS, packages, network interfaces, listening ports, processes, users, services and kernel modules — updated from live events, with history of what changed.
6. `compliance-mapping/` — Map this machine's check results to NIST 800-53, PCI DSS v4, HIPAA, GDPR Art. 32 and CIS Controls v8 (D-046, Proposed). *(new in the rebuild)*

## Tools exposed
| Tool | Effect | Spec |
|---|---|---|
| `config_check.list_policies` | read | config-check |
| `config_check.run_policy` | read | config-check |
| `config_check.get_results` | read | config-check |
| `config_check.get_score` | read | config-check |
| `config_check.explain_check` | read | config-check |
| `config_check.add_policy` | write | config-check |
| `vuln_check.import_db` | write | vuln-check |
| `vuln_check.status` | read | vuln-check |
| `vuln_check.list_findings` | read | vuln-check |
| `vuln_check.summary` | read | vuln-check |
| `secret_scan.scan_path` | read | secret-scan |
| `secret_scan.scan_repo` | read | secret-scan |
| `secret_scan.list_findings` | read | secret-scan |
| `secret_scan.suppress` | write | secret-scan |
| `secret_scan.fix_permissions` | write | secret-scan |
| `secret_scan.install_git_hook` | write | secret-scan |
| `dependency_scan.scan_project` | read | dependency-scan |
| `dependency_scan.check_package` | read | dependency-scan |
| `dependency_scan.list_findings` | read | dependency-scan |
| `system_map.get_inventory` | read | system-map |
| `system_map.get_process_tree` | read | system-map |
| `system_map.list_ports` | read | system-map |
| `system_map.list_packages` | read | system-map |
| `system_map.owning_package` | read | system-map |
| `system_map.get_diff` | read | system-map |
| `compliance.list_frameworks` | read | compliance-mapping |
| `compliance.report` | read | compliance-mapping |
| `compliance.export` | read | compliance-mapping |

## Section budget
Scheduled scans run at low priority (nice 19, idle I/O class); a full Config Check < 30 s, Vuln Check < 60 s for 3,000 packages, Secret Scan of a 10 GB home dir < 10 min at ≤ 50 MB/s; idle cost ~0.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] Section runs standalone against the listed mocks/fakes
- [ ] Every user-visible capability has a tool (P4); every tool descriptor validates against `tool-schema.md`
- [ ] Every emitted event validates against `event-schema.md`
- [ ] Section budget met (measured by the benchmark named in its tech specs)
- [ ] All modules pass on mock-module-host using fixture roots (no root needed)
- [ ] No secret value appears in any event, store or log (verified with the demo workspace)
- [ ] Config Check policies contain only text written for Symbiot (clean-room review checklist signed)

## Do not touch
- Capture, pipeline, executor internals
- Package installation (tools here are read/assess only, except where stated)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
