# Agent Lifecycle — `symbiotd` from install to uninstall

One page that ties together the specs that "create" the Agent. It adds no
behavior of its own; each step points at the spec that defines it. Diagram:
`00-foundation/diagrams/03-agent-lifecycle.mmd`.

| # | Stage | What happens | Defined in |
|---|-------|-------------|-----------|
| 1 | Install | `.deb`, `.rpm` or PKGBUILD installs `symbiotd`, the `symbiot` CLI and the hardened systemd unit, creates the `symbiot` group and folders, and runs the kernel preflight first (aborting with the plain requirement on unsupported systems). `symbiot doctor` checks kernel, BTF, cgroup v2, nftables, fanotify, group and socket, and prints fixes. | `13-cli-and-packaging/install-and-service`, `99-integration/packaging` |
| 2 | First start | Takes the single-instance lock; refuses kernels older than 5.15 or without BTF with a plain reason (exit 4). | `01-runtime/process-and-privileges` |
| 3 | Keys and storage | Creates the 256-bit storage key (0600), opens the encrypted database, runs migrations. | `01-runtime/encrypted-storage` |
| 4 | Start in order | config → storage → redactor → pipeline → executor → modules → Tool API; each stage logs its duration. | `01-runtime/process-and-privileges`, `01-runtime/module-loader` |
| 5 | Attach probes | eBPF programs for process, network, DNS, syscall and file load; udev and fanotify sources start. | `02-capture-core/*` |
| 6 | Harden | Capabilities drop to the fixed set and the drop is verified from `/proc/self/status`. | `01-runtime/process-and-privileges` |
| 7 | Ready | Local socket `0660 root:symbiot` listens; systemd gets `READY=1`; watchdog pings start. | `12-tool-api/local-socket-server` |
| 8 | Protect | Events flow through the pipeline; rules and ML raise alerts; nothing changes on the machine without PLAN → CONFIRM → EXECUTE. | `03-event-pipeline/*`, `04-action-executor/*` |
| 9 | Self-protect | Every 30 s probes are verified and re-attached; tampering with binary, config, keys or unit, or a debugger attaching, becomes an ACT NOW alert; an unclean stop is recorded at next start. | `01-runtime/self-protection` |
| 10 | Pair | `symbiot pair` prints a one-time code; a remote App pairs over pinned mTLS; clients can be listed and revoked. | `12-tool-api/pairing-and-auth`, `01-frontend/02-connections-ui/paired-devices-ui` |
| 11 | Operate headless | Every capability is available from the `symbiot` CLI with plain output and `--json`. | `13-cli-and-packaging/commands`, `cli-output-design`, `headless-confirmations` |
| 12 | Report health | `system.status` gives capture state, latency, modules, drops, CPU/RSS; the App shows it in the status bar and the Agent Health strip. | `01-runtime/health-and-metrics`, `01-frontend/01-ui-shell/agent-health-strip` |
| 13 | Reload | SIGHUP reloads config without restart. | `01-runtime/config-system` |
| 14 | Update | Package upgrade restarts the service; migrations run once; the audit chain continues. Updating `symbiotd` is forbidden to AI actors. | `13-cli-and-packaging/install-and-service`, `contracts/operator-permissions.md` §2 |
| 15 | Stop | SIGTERM shuts down in reverse order within 5 s, else exit 5 naming the component that hung. | `01-runtime/process-and-privileges` |
| 16 | Uninstall | Stops the service, releases the Kill Switch, removes all `symbiot_*` nftables tables and the Symbiot CA from every trust store in the ledger; data and keys are deleted only on purge. | `13-cli-and-packaging/install-and-service`, `09-traffic-and-privacy/tls-interception` |
