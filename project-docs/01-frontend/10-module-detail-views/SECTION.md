# Section: 01-frontend/10-module-detail-views

**New in the rebuild.** Closes the gap found when every Agent tool was checked against the App: these modules had tools but no screen.

## Purpose
One detail screen per detection, collection and response module — file changes, malware and rootkit results, kernel activity, suspicious lookups, threat lists, containers, scheduled tasks, log sources, and everything blocked or quarantined, and the full system inventory — each plain-language first with the technical truth one click away. Together with `08-feature-views/modules-ui` this is Symbiot's equivalent of Wazuh's module dashboards, for one machine.

## Owns
- `app/src/features/module-details/`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|---|---|
| `00-foundation/contracts/app-feature-interface.md` | 1.0.0 |
| `00-foundation/contracts/tool-api.md` | 1.1.0 |
| `00-foundation/contracts/event-schema.md` | 1.1.0 |
| `00-foundation/contracts/alert-schema.md` | 1.0.0 |
| `00-foundation/contracts/action-schema.md` | 1.0.0 |

Plus always: `00-foundation/vision.md`, `principles.md`, `glossary.md`, `architecture.md`, `tech-stack.md`, `decisions-log.md`, `plain-language-guide.md`, `design/*`.

## Decisions relied on
D-017, D-029, D-031 (Proposed)

## Mocks used for standalone testing
- `app/src/testkit`
- `mock-agent` scenarios: `sysupd_exfil`, `quiet_day`, `dga_dns`, `ssh_bruteforce`, `cron_persistence`, `docker_exec`, `rootkit_hidden_pid` (see `mocks/fixtures.md`)

## Specs in this section (build order)
1. `file-changes-view/` — File integrity: change timeline, before/after with diff, watched paths, re-check all.
2. `threat-scan-results/` — Malware and rootkit results, engines, on-demand scans, YARA rules.
3. `kernel-watch-view/` — Root commands, privilege gains, kernel modules, memory reading, fileless execution, foreign eBPF, sniffing.
4. `dns-watch-view/` — Machine-generated and look-alike domains, NXDOMAIN storms, beaconing, with the reasons behind each score.
5. `threat-intel-lists/` — Known-bad and allow lists, imports, opt-in feeds, lookups.
6. `containers-view/` — Docker containers, exec sessions, events, unused-image cleanup.
7. `cron-history-view/` — Cron entries and timers in plain words, diffs and run history.
8. `log-sources-view/` — Log sources, decoder tester, SSH/sudo summary with block.
9. `blocks-and-quarantine-vault/` — Everything blocked, locked or quarantined, with undo, history and manual actions.
10. `system-inventory-view/` — Hardware, OS, network, ports with programs, packages, users, services, kernel modules, and what changed.

## Agent tools called
| Agent tool / method | First used in |
|---|---|
| `file_watch.get_changes / get_diff / list_paths / add_path / remove_path / baseline_scan` | file-changes-view |
| `threat_scan.list_engines / scan_path / scan_process / run_rootkit_check / add_yara_rules` | threat-scan-results |
| `quarantine.isolate_process / quarantine_file` | threat-scan-results |
| `kernel_watch.list_recent / get_watch_set` | kernel-watch-view |
| `dns_watch.list_recent / explain_domain / allow_domain` | dns-watch-view |
| `lookups.list / update` | threat-intel-lists |
| `threat_intel.list_feeds / import_list / update_feeds / remove_list / lookup` | threat-intel-lists |
| `container_watch.list_containers / list_images / remove_images` | containers-view |
| `cron_watch.list_entries / get_history` | cron-history-view |
| `log_stream.list_sources / add_file / remove_file / test_decoder` | log-sources-view |
| `response.block_ip` | log-sources-view |
| `response.list_blocks / unblock_ip / unlock_user` | blocks-and-quarantine-vault |
| `response.block_domain / stop_process / kill_process / lock_user / remove_file / restart_service` | blocks-and-quarantine-vault |
| `quarantine.list / release_process / restore_file / purge` | blocks-and-quarantine-vault |
| `audit.query` | blocks-and-quarantine-vault |
| `system_map.get_inventory / list_ports / list_packages / owning_package / get_diff` | system-inventory-view |

## Provides (services / exports for other sections)
- None

## Section budget
Tables virtualized (10k rows smooth); each view interactive < 300 ms after navigation.

## Section acceptance criteria
- [ ] Every spec's named tests pass
- [ ] The section's `FeatureModule` mounts in the testkit shell with fakes and with `mock-agent`
- [ ] Every user action is also a palette command; every Agent-changing action goes through `ActionUI` (never `confirm` directly)
- [ ] All states listed in each spec are implemented and covered by a visual test
- [ ] Keyboard-only use works for every flow; no text below design-token minimum sizes
- [ ] Every destructive action (`container_watch.remove_images`, `response.kill_process`, `quarantine.purge`) shows the DESTRUCTIVE tag and the irreversible confirm
- [ ] Every view has an empty state that says what the module watches and that nothing was found

## Do not touch
- Agent code
- Shared components (request changes via `01-frontend/01-ui-shell`)
- `08-feature-views/modules-ui` (it links here; it does not embed these views)

## Open questions
None. (Proposed decisions listed above must be Accepted before handoff — see definition-of-ready.md.)
