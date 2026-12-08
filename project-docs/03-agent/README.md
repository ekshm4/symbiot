# Agent — `symbiotd`, in build order

The headless Rust daemon on every protected machine — the Wazuh agent and the Wazuh manager in one (see `00-foundation/AGENT-VS-WAZUH.md`). `AGENT-LIFECYCLE.md` walks from install to uninstall.

| Section | Specs | New | Behaviors | Tools | Purpose |
|---|--:|--:|--:|--:|---|
| `01-runtime` | 6 | — | 43 | 8 | The body of `symbiotd`: starts safely as a privileged service, loads modules, holds config and encrypted storage, protects itself, and reports health. Every other… |
| `02-capture-core` | 8 | — | 50 | 0 | See what the machine does as it happens: program starts and exits, network connections, DNS lookups, sensitive syscalls, file changes and device activity — using… |
| `03-event-pipeline` | 8 | 3 | 58 | 20 | Turn the raw flood of observations into trustworthy, enriched, stored events and alerts: queue safely, normalize, enrich (GeoIP, IOC, lineage, first-seen), store, run… |
| `04-action-executor` | 5 | — | 31 | 8 | The only place where anything changes on a machine: validates plans, applies execution profiles and actor permissions, waits for human confirmation, runs steps in… |
| `05-detection-modules` | 5 | — | 39 | 21 | Five modules that spot threats as they happen: File Watch (file integrity), Threat Scan (malware and rootkits), Kernel Watch (dangerous system calls), DNS Watch… |
| `06-assessment-modules` | 6 | 1 | 40 | 28 | Five modules that check how safe the machine is set up, not just what it does: Config Check (hardening policies), Vuln Check (known security holes in installed… |
| `07-collection-modules` | 5 | 1 | 30 | 15 | Four modules that collect what capture can't see directly: Log Stream (system and app logs), Container Watch (Docker), Cron Watch (scheduled tasks) and Health Probes… |
| `08-response-modules` | 4 | — | 30 | 25 | Four modules that act when something is wrong — always through PLAN → CONFIRM → EXECUTE: Response (block IPs, stop programs, lock accounts), Quarantine (freeze and… |
| `09-traffic-and-privacy` | 5 | — | 30 | 17 | See and control what apps send over the web: a local transparent proxy, optional TLS interception per app, deep traffic inspection (domain, method, status, headers —… |
| `10-media-pipeline` | 4 | — | 21 | 11 | Private camera and microphone control from the prototype: a Symbiot virtual camera with local background blur/replace, frame delay and mirror; microphone gain, noise… |
| `11-ml-engine` | 5 | — | 27 | 15 | Symbiot learns what is normal for *this* machine from the user's own labels: stores labels and suggestions, enforces the 1,000-label training gate, exports datasets,… |
| `12-tool-api` | 6 | — | 37 | 2 | The one door into the Agent: serves the Tool API over the local socket and (after pairing) over mTLS, authenticates clients and identifies actors, publishes the tool… |
| `13-cli-and-packaging` | 4 | 1 | 27 | 0 | The `symbiot` command: everything the App can do, from a terminal — status, events, alerts, scans, watches, rules, plans and confirmations — plus pairing and… |
| **Total** | **71** | **6** | **463** | **170** | |

## In this folder
- `AGENT-LIFECYCLE.md` — install → start → harden → self-protect → update → uninstall.
- `<nn>-<section>/SECTION.md` — the brief a build agent starts from (owned paths, contracts, mocks, build order, tools, acceptance, do-not-touch).
- `<nn>-<section>/<spec>/product.md` — what and why: numbered testable behavior, plain-language strings, tools, states.
- `<nn>-<section>/<spec>/tech.md` — greenfield plan: target files, units, one named test per behavior.

Sections depend only on `00-foundation` contracts and mocks, never on each other's code (P10).
