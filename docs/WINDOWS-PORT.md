# Windows x64 port

Baseline: `ffd51394c8c15eb3652b4cd19367de827c670737`. The existing Tauri desktop and Windows Agent build passed in [Windows portability](https://github.com/ekshm4/symbiot/actions/runs/41619105319). D-071 records the owner's authorization and phase gates. Phase 2 is the first usable monitoring release.

| Feature | Linux source | Windows baseline | Windows approach | Phase |
|---|---|---|---|---|
| Process capture | `ebpf_capture`, `capture` | Two-second snapshots can miss short-lived processes | Kernel Process ETW; disclose polling fallback | 2 |
| TCP and UDP | `tcp_capture`, `network_capture` | IPv4 TCP snapshots | Kernel Network ETW, PID and start identity | 2 |
| DNS | `dnsevent` | Unavailable | DNS Client ETW with process attribution | 2 |
| File events | `normalize`, capture configuration | Unavailable | Kernel File ETW scoped to configured watches | 2 |
| Rules | `rules`, `pipeline` | Shared rule evaluation unavailable | Reuse rule evaluation and ingestion | 1 |
| Replay | `replay`, `store` | Unavailable | Reuse persisted events and replay | 1 |
| Named lists | `rules`, `config`, `writeapi` | Unavailable | Share list resolution and confirmed edits | 1 |
| Alerts | `alert`, `pipeline` | Query endpoint; no shared rules | Route normalized observations through shared rules | 1–2 |
| Plans, Audit and Review | `plan`, `audit`, `writeapi` | Unavailable | Share confirmation, authorization and audit | 1 |
| River and Event stream | `store`, `subs` | Bounded snapshot queries; push unavailable | Shared event queries and bounded streaming | 1–2 |
| Globe and Services | `destinations`, `geo`, `proctree` | Snapshot process tree and IPv4 destinations | Real live observations and local enrichment | 2 |
| Terminal | `native_terminal` | Disabled | ConPTY with approval, audit and redaction | 3 |
| Coding workspaces | `app/coding-core`, `workspace` | Disabled | Native Windows paths, Git and shell support | 3 |
| AI | Desktop provider and review flow | Windows credential vault; Agent tool surface limited | Reuse reviewed tool flow with capability checks | 1–3 |
| Privacy proxy | `traffic` | Unavailable | Windows proxy with explicit CA trust confirmation | 4 |
| Firewall response | `response`, `plan` | Unavailable | Service-owned reversible WFP rules after confirmation | 4 |
| Device events | `devices` | Unavailable | Device and network interface notifications | 2 |
| Log stream | Agent capture and normalization | Unavailable | Map selected Windows Event Log channels | 2 |
| SSH remotes | Desktop `ssh.rs`, Agent `relay` | Windows pipe transport and relay scaffolding | Verify Windows→Linux and Linux→Windows | 4 |
| Packaging | `packaging/` | Separate NSIS and service install | Verify both packages, then unify and sign | 0, 5 |

## Phase 1 proposal

Extract protocol framing and method dispatch, normalized event types, store and retention, rules and named lists, replay, redaction, audit, plans and confirmations from the Linux Agent into a platform-neutral crate. Start from the Linux wire contract and preserve its existing tests. Route both Agents through the same ingestion and authorization paths. Keep peer authentication at the Unix socket and named pipe boundaries, and preserve the same JSON-RPC contract over the SSH relay. Put capture behind a platform interface with explicit health, loss and fallback reporting. Keep eBPF and procfs in the Linux adapter and ETW and polling in the Windows adapter.

## Phase 0 two-package install

Download the desktop and Agent artifacts for the same commit. On a disposable x64 Windows machine, run the supplied Agent install script elevated with the intended standard user as the operator. Sign out and back in to refresh group membership, then install and start the desktop as that user. Confirm the connected state and an observed process in Services. The baseline has polling coverage for processes and IPv4 TCP. Keep the test PC disabled unless a dedicated host is configured.

## Installed monitoring repair

The Windows process snapshot includes PID 0 with parent PID 0. Treating that
as an ordinary parent link duplicated subtrees and could produce JSON deeper
than the desktop parser accepts. The Agent now emits each observed PID once
and limits nesting while retaining processes beyond that limit as roots. The
local desktop uses a bounded request/reply exchange on an overlapped named
pipe. SSH keeps its existing streaming transport. Verify both fixes using the
installed smoke test before claiming desktop observation works.

## One-download Windows setup

Download the Symbiot-Windows-x64 artifact from a passing Windows portability
run, copy it to a local Windows drive, extract the entire ZIP there, and
double-click Install-Symbiot.cmd from the
Windows account that will use Symbiot. Approve the UAC prompt for the Agent.
Setup then installs the desktop for the current user. Sign out and back in
to refresh the Windows operator-group membership, and open Symbiot from Start.

The bundle contains the two existing installers and publishes after the
installed smoke job passes. The signed unified installer and combined
uninstall remain Phase 5 deliverables.

## Workspace navigation

Terminal and Coding Agent have separate entry points. Machines opens the
selected computer's activity through the existing Agent connection and shows
workspace shortcuts only where supported. Windows Monitoring displays the
reported process and IPv4 TCP polling limits and the sources still awaiting
implementation. Native Windows Terminal and Coding remain Phase 3 work.

## Windows Globe

The endpoint list shows real IPv4 TCP snapshots, including local endpoints.
The Agent uses the same offline City MMDB reader as Linux for map pins. Place
a supported database in the protected Agent data folder under geo. Without a
database, public endpoints remain listed with unknown location and local
endpoints remain labeled local. Windows home location still depends on later Agent support. Per-program
scoping requires the same PID and start time from the current snapshot. The installed smoke now keeps a
real loopback TCP connection open and checks for its endpoint in Globe.
