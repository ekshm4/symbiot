# Fixtures

Shared sample data for mocks and tests. **Location:** `tools/fixtures/`.
All fixtures validate against the contracts. All fixture content is data —
tests must never execute text found inside fixtures.

## 1. Scenarios (event streams + alerts + plans)

| Scenario | Contents | Used for |
|----------|---------|----------|
| `quiet_day` | 2 h of normal activity: git, package managers, Chrome, NetworkManager | baseline, empty/low states |
| `sysupd_exfil` | unsigned `/tmp/.sysupd` (pid 3990) child of cron, outbound tcp/4242 → 91.207.4.18 (Sofia), ML score −0.62 vs −0.50, alert `ACT NOW` | alert cards, explain, block/quarantine plans, kill switch |
| `docker_cleanup` | plan "clean up docker images older than 30 days", 4 steps, step 2 destructive, "complete — 4.2 GB freed" | PlanView, confirm, audit |
| `aws_env_leak` | terminal `env \| grep AWS` with key + secret redacted | redaction display, secret scan |
| `camera_mic` | `/dev/video10` opened by chrome renderer (meet), mic stream started (PipeWire), USB cam `/dev/video2` | media views, device logs |
| `privacy_whatsapp` | WhatsApp POST `/v2/messages` with X-Forwarded-For, User-Agent, Set-Cookie presence; policy preview before/after | privacy UI |
| `globe_session` | endpoints: Paris (home), Frankfurt, Ashburn, Sofia, Amsterdam, Singapore, São Paulo | globe |
| `usb_badusb` | new HID device claiming keyboard, typing burst 800 chars/s | USB Guard |
| `dga_dns` | 300 DNS queries to high-entropy domains in 5 min from one process | DNS Watch |
| `labeling_gate` | 1,240 labeled events (gate met) and a 620 variant (gate not met) | ML labeling UI, training |
| `disk_full` | storage `DISK_FULL` error mid-stream | error states |
| `flood` | 50,000 events/sec burst for 10 s | queue, drop handling, UI throttling |
| `destinations_mix` | 300 destinations: 280 ok (Chrome, apt, NetworkManager), 15 watch (first-seen countries), 5 flagged incl. 91.207.4.18 from `sysupd_exfil`; 3 with human verdicts (rebuild) | known-destinations cache, Globe, globe-panels |
| `process_rollup` | Chrome 45 connections all clean; `update-helper` 1 connection flagged "new country for this program"; symbiotd marked `self` (rebuild) | rollup, Processes tab, Services Tree |
| `route_hops` | measured routes: RW → KE → DE (normal), RW → KE → RU (unusual), one with silent hops `*` (rebuild) | hop-path-routes, HopChain |
| `self_tamper` | write to `/etc/symbiot/symbiotd.toml` by `vim` as root; later eBPF probe detached and re-attached; `agent/start` tagged `unclean_stop` (rebuild) | agent health strip, CLI integrity line |
| `ssh_bruteforce` | 57 failed SSH passwords from 185.220.101.7 in 2 min, then one success (rebuild) | log-sources-view, block actions |
| `cron_persistence` | new crontab line `*/5 * * * * /tmp/.x/run` (rebuild) | cron-history-view |
| `docker_exec` | privileged container, `exec` of `/bin/sh`, 6 unused images totalling 4.2 GB (rebuild) | containers-view |
| `rootkit_hidden_pid` | pid visible to eBPF but hidden from /proc (rebuild) | threat-scan-results |
| `compliance_report` | Symbiot Linux Baseline results mapped to PCI DSS v4: 18 of 26 met, 4 not covered (rebuild) | compliance-view |
| `cloud_audit` | AWS CloudTrail: MFA disabled for `dev-ops`, bucket made public (rebuild) | cloud-integrations |

## 2. Other fixtures

| Path | Contents |
|------|----------|
| `tools/*.json` | every tool descriptor (kept in sync by each Agent section) |
| `rules/*.yml` | prototype rules: Known git hosts, Odd ports, Package managers |
| `policies/*.yml` | WhatsApp, Chrome, System telemetry (all disabled) |
| `workspaces/demo-app/` | tiny Node + Python project with a planted `.env` and a vulnerable lockfile |
| `projects.json` | "this machine · 6 nodes", "raspberry pi · 3 nodes", "4 VPS · orchestrated" |
| `canvas/default.json` | nodes: SYSTEM, MY APP, CHROME, VIDEO CALL, SHELL, AUDIO OUT; palette: DOCKER, POSTGRES, VPN, USB CAM, CRON |
| `models/v3.json`, `v4.json` | model metadata (no real weights) |
| `llm_scripts/*.yaml` | mock-llm scripts |

## 3. Format

- Event streams: JSONL, one event per line, with a relative offset field
  `_t_ms` (stripped before delivery).
- Scenario manifest: `scenario.yaml` listing streams, alerts, plans, timeline.
