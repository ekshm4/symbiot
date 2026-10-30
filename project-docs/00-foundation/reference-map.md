# Reference Map (planning agent only)

> **Build agents: do not read this file and do not open the referenced
> repositories.** Everything a build agent needs is written into its spec.
> This map exists so the planning agent can research behavior and then
> describe it in Symbiot's own words.

## Clean-room rules

1. Read reference projects to understand **behavior and edge cases** only.
2. Write specs in our own words, with our own names, schemas and examples.
3. Never paste code, rule files, decoder files, SCA/CIS policy YAML or
   documentation text into a spec.
4. Never cite a reference file path inside a spec handed to a build agent.
5. CIS benchmark content has its own license terms — Config Check policies
   are written by us from public hardening guidance.

## References

| Project | Version / commit | License | Use |
|---------|------------------|---------|-----|
| `wazuh/wazuh` | v5.1.0-alpha0 · `6513e55` (2026-09-15) | GPLv2 (core), AGPLv3 (`src/engine`) | host-security capability set |
| `warpdotdev/warp` | as inspected for 01-warp-patterns-reference | AGPLv3 (app), MIT (`warpui`, `warpui_core`) | UI language, execution profiles, spec process |
| MITRE ATT&CK | enterprise matrix | MITRE ATT&CK terms of use | technique IDs for tagging (use MITRE's official data, not Wazuh's copy) |

## Wazuh → Symbiot module map

| Symbiot module (section) | Wazuh area | Keep | Change | Drop |
|--------------------------|-----------|------|--------|------|
| File Watch (03-agent/05) | `src/syscheckd` (incl. `src/ebpf`, `whodata`) | watch paths, create/modify/delete, hashes, diffs, who-did-it | eBPF-first, live; no periodic full scan by default (optional baseline scan) | Windows registry |
| Threat Scan (03-agent/05) | `src/rootcheck`, FIM+YARA pattern, CDB lists | rootkit behavior checks, hidden process/port checks, signature slot | triggered at exec time by eBPF; YARA/ClamAV as optional engines | Windows checks |
| Kernel Watch (03-agent/05) | auditd integration (`whodata`), audit rules | root commands, privilege changes, promiscuous NIC, abnormal exits, audit tamper | pure eBPF, no auditd dependency | — |
| DNS Watch (03-agent/05) | — (not in Wazuh) | — | new | — |
| Threat Intel (03-agent/05) | engine IOC enrichment (`iockvdb`), CDB lists | IOC lookup on IP/domain/hash | local lists, offline import | cloud lookups by default |
| Config Check (03-agent/06) | `wazuh_modules/sca`, `ruleset/sca` | policy → checks → pass/fail/not-applicable, remediation text | our own YAML format and our own policies | Windows/macOS policies |
| Vuln Check (03-agent/06) | `vulnerability_scanner`, `content_manager` | package inventory vs CVE feed, offline feed | simplified severities + plain explanations | indexer dependency |
| Secret Scan (03-agent/06) | — | — | new | — |
| Dependency Scan (03-agent/06) | — | — | new (npm/pip/cargo lockfiles) | — |
| System Map (03-agent/06) | `syscollector`, `data_provider`, `dbsync` | hardware, OS, packages, interfaces, ports, processes; diff-based updates | refreshed live from eBPF events | agent-manager sync |
| Log Stream (03-agent/07) | `src/logcollector` | files, journald, syslog, multiline, rotation handling | output into event pipeline directly | Windows eventchannel |
| Container Watch (03-agent/07) | `wm_docker`, docker-listener wodle | Docker events stream | read-only socket, Podman later | — |
| Cron Watch (03-agent/07) | — (prototype) | — | new: crontab diff + run records | — |
| Health Probes (03-agent/07) | `wm_command` | disk, load, memory | process list + USB moved to live eBPF/udev | arbitrary remote commands |
| Response (03-agent/08) | `src/active-response`, `os_execd` | block IP, disable account, firewall helpers | proposal-only, via PLAN→CONFIRM→EXECUTE | auto-exec, agent restart via manager |
| Quarantine (03-agent/08) | — (prototype) | — | new | — |
| USB Guard (03-agent/08) | — | — | new | — |
| Kill Switch (03-agent/08) | — | — | new | — |
| Event pipeline + Rules Engine (03-agent/03) | `src/engine` | pipeline shape: pre-filter → decode → enrich (geo/IOC/kv) → filter → output; ECS-style field naming | own YAML rule format; runs on-host; unified with label-candidate rules | indexer outputs, cluster sync |
| MITRE tagging (03-agent/03) | `ruleset/mitre` | technique IDs on rules/alerts | load from MITRE official data | — |

**Dropped entirely (fleet/manager/cloud):** `remoted`, `os_auth`, `addagent`,
`client-agent`, `wazuh_modules/agent_upgrade`, `task_manager`,
`indexer_connector`, `api`, `framework`, cloud wodles (AWS, Azure, GCP),
GitHub/Office 365/MS Graph modules, `win32`, macOS paths, agentless
monitoring.

**Amended in the rebuild:** cloud audit sources return as an opt-in module (D-047, Proposed);
regulatory compliance returns as single-machine mapping (D-046, Proposed); the
manager/fleet tier stays dropped (D-048, Rejected); Windows/macOS deferred (D-052).

**Worth studying before writing 03-agent/02 and 03-agent/05 specs:**
`src/syscheckd/src/ebpf` (their eBPF FIM backend) and the `whodata` audit
parsing (which syscall facts they attach to a file change).

## Warp → Symbiot pattern map

| Warp pattern | Symbiot use | Section |
|--------------|-------------|---------|
| Agent Mode with confirmation gating | PLAN → CONFIRM → EXECUTE | 03-agent/04, 01-frontend/04 |
| Execution profiles | execution profiles | 03-agent/04 |
| Blocks (command + output unit) | terminal blocks | 01-frontend/06 |
| Entity-Handle UI state | Zustand slice per view + selectors | 01-frontend/01 |
| GUI + headless share one core | Agent + CLI + App share Tool API | 03-agent/12, 03-agent/13 |
| `specs/` product + tech | spec template | 00-foundation |
| Command palette, dark mono aesthetic | UI shell + design tokens | 01-frontend/01, design/ |

## Prototype → Symbiot map

| Prototype area | Agent section | App section |
|----------------|--------------|-------------|
| Project switcher | 12-tool-api | 02-connection-manager |
| Canvas + component palette + drafted commands | 12-tool-api (tools) | 07-canvas-builder |
| Video/audio editors, device logging | 10-media-pipeline | 08-feature-views/media-controls-ui |
| Event stream, redaction | 02-capture-core, 03-event-pipeline | 03-user-layer/event-stream-view |
| Review & label, dataset gate, training, model versions | 11-ml-engine | 08-feature-views/ml-labeling-ui |
| Rules (pre-label candidates) | 03-event-pipeline/rules-engine | 08-feature-views/rules-ui |
| Terminal blocks, NL routing, anomaly card | — | 06-coding-agent, 03-user-layer |
| Agent plan panel | 04-action-executor | 04-action-confirm-ui |
| Globe | 03-event-pipeline/enrichment | 09-visual-views/globe |
| Deep traffic inspection | 09-traffic-and-privacy | 08-feature-views/traffic-inspector-ui |
| Process hierarchy + quarantine | 06/system-map, 08/quarantine | 09-visual-views/services-tree |
| Privacy header policies, rewrite preview, DoH | 09-traffic-and-privacy | 08-feature-views/privacy-policies-ui |

## Wireshark → Symbiot map (added in the rebuild)

| Wireshark / packet-tool idea | Symbiot equivalent | Section |
|------------------------------|--------------------|---------|
| Capture every flow | eBPF network + DNS capture (no pcap, no promiscuous mode) | 03-agent/02 |
| Protocol dissection of HTTP(S) | local transparent proxy + opt-in TLS interception, headers only, bodies never stored | 03-agent/09 |
| Conversations / endpoints statistics | known-destinations cache + process rollup | 03-agent/03 |
| GeoIP map | Globe + globe-panels | 01-frontend/09 |
| Display filters | Event Stream filters, Traffic inspector filters, Globe program filter | 01-frontend/03, /08, /09 |
| Traceroute | opt-in hop-path routes (D-045) | 03-agent/03 |

## Network-map pitch → Symbiot map (added in the rebuild)

A pitch described "Wireshark + map + brain": sniff flows, dedupe per IP,
enrich in the background, flag weird routes, show a live map and a process list.

| Pitch step | Symbiot | Difference |
|-----------|---------|------------|
| Sniff with libpcap/npcap | eBPF capture | Linux-only, process-aware at the kernel |
| Deduplicate + cache per IP | `known-destinations-cache` | persistent, verdict + human override |
| Reverse DNS + GeoIP + ASN + one traceroute | DNS/SNI observed passively + local GeoIP/ASN; route probing opt-in | no active reverse DNS (enrichment non-goal) |
| "Brain" flags routes/processes | rules + threat intel + isolation forest + unusual-route rule | learned locally from the user's labels |
| Live map + process list | Globe + globe-panels (ENDPOINTS / PROCESSES) | same palette as every other risk signal |

## Warp additions (rebuild)

| Warp feature | Symbiot | Decision |
|-------------|---------|----------|
| Warp Drive (cloud-synced workflows, notebooks, env vars) | local saved commands and notebooks, export as a file | D-049 rejected sync, D-050 local |
| Notebooks | `saved-commands-and-notebooks` | D-050 |
