# Symbiot Agent vs Wazuh

**For the owner and the planning agent.** Build agents never need this file;
everything they need is in their specs. Clean-room rules from
`reference-map.md` still apply: behavior is described in Symbiot's own words,
and no Wazuh code, rules, decoders or policy files are used (P11, D-007).

## 1. The short version

A Symbiot Agent (`symbiotd`) is installed on every machine it protects,
runs headless as a system service, and keeps working with the App closed —
like a Wazuh agent. Unlike a Wazuh agent, it does not report to a manager.
Symbiot has no server tier (D-005), so each Agent **also does the manager's
job**: decoding, enrichment, rules, alerting, vulnerability matching,
storage and the API. The App connects to each Agent directly and only views
and controls; the data stays on the machine.

| Wazuh piece | What it does there | Symbiot |
|-------------|-------------------|---------|
| Wazuh agent | collects logs, file integrity, rootkit checks, inventory, config checks, Docker; runs active responses | `symbiotd` capture core + modules (`03-agent/02`, `/05`–`/10`) |
| Wazuh manager | decoders, rules, alerting, vulnerability detection, API, agent enrollment | also `symbiotd`: pipeline, rules, ML, encrypted storage, Tool API, pairing (`03-agent/03`, `/04`, `/11`, `/12`) |
| Wazuh indexer | stores and searches everything centrally | not needed — each Agent's encrypted SQLite store (`03-agent/01/encrypted-storage`) |
| Wazuh dashboard | shows everything | Symbiot App (`01-frontend`, `02-backend`) |
| `agent-auth` / enrollment | adds agents to a manager | pairing with a one-time code, App ↔ Agent (`03-agent/12/pairing-and-auth`) |

## 2. Capability map

| Wazuh capability | Symbiot | Status | Screen |
|------------------|---------|--------|--------|
| Security events / threat hunting | event pipeline + Event Stream | kept | `01-frontend/03-user-layer/event-stream-view`, alert cards |
| File integrity monitoring (syscheck, whodata) | File Watch, eBPF-first with who-did-it | kept, changed | `10-module-detail-views/file-changes-view` |
| Rootcheck / malware detection | Threat Scan (hash lists, YARA, ClamAV, rootkit checks) | kept, changed | `threat-scan-results` |
| Audit / privileged activity | Kernel Watch (pure eBPF, no auditd) | kept, changed | `kernel-watch-view` |
| Threat intelligence / CDB lists | Threat Intel + lookup lists, offline import, opt-in feeds | kept | `threat-intel-lists` |
| Security Configuration Assessment | Config Check with Symbiot's own policies | kept, changed | `08-feature-views/modules-ui` |
| Vulnerability detection | Vuln Check (OSV, offline) + Dependency Scan | kept, extended | `modules-ui` |
| System inventory (syscollector) | System Map, live from eBPF | kept, changed | `system-inventory-view`, Services Tree |
| Log data collection (logcollector) | Log Stream with Symbiot decoders | kept | `log-sources-view` |
| Docker listener | Container Watch | kept | `containers-view` |
| Active response | Response + Quarantine, always PLAN → CONFIRM → EXECUTE | kept, changed (never automatic) | `blocks-and-quarantine-vault`, Plan View |
| MITRE ATT&CK | MITRE tagging from MITRE's own data | kept | chips on alerts and findings |
| Regulatory compliance (PCI DSS, GDPR, HIPAA, NIST, TSC) | single-machine compliance mapping | returned as Proposed (D-046) | `compliance-view` |
| Cloud security (AWS, Azure, GCP, Office 365, GitHub) | opt-in cloud audit sources | returned as Proposed (D-047) | `cloud-integrations-settings` |
| Agent management, cluster, indexer, RBAC | — | rejected (D-048, reaffirms D-005) | project switcher and paired devices cover several direct Agents |
| Windows registry, event channel, macOS | — | deferred after v1 (D-052) | — |
| Agentless monitoring | — | dropped | — |

## 3. What Symbiot adds that Wazuh does not have

DNS Watch (DGA, look-alikes, beaconing), Secret Scan, Dependency Scan with a
pre-install check, Cron Watch, USB Guard, Kill Switch, Quarantine,
traffic and privacy (transparent proxy, opt-in TLS inspection, header
policies, DoH — the Wireshark-style part), the private media pipeline, the
local ML engine trained on the user's own labels, the known-destinations
cache and Globe, the AI layer (Copilot, Operator, Explain), the coding
agent and Warp-style terminal, and plain language on every alert.
