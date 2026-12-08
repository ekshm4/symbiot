# Product Spec: eBPF Network Capture

**Section:** 03-agent/02-capture-core · **Spec:** ebpf-network
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Capture every TCP connection, TCP accept and UDP flow with the owning process, as it happens.

## Problem
Knowing *which program* talks to *which server* is the core signal for exfiltration and command-and-control detection, and the Globe/Traffic views need it live.

## Goals
- Outbound TCP connects and inbound accepts with process attribution
- UDP flows (aggregated)
- Bytes in/out per flow on close
- IPv4 and IPv6

## Non-goals
- Packet payload capture (DNS is its own spec; HTTP is 03-agent/09)
- GeoIP/ASN enrichment (03-agent/03)

## Behavior
1. Every outbound TCP connect produces `network/connection` with pid, process name, source/destination IP and port, direction `outbound`, within 20 ms p99.
2. Every accepted inbound TCP connection produces `network/connection` with direction `inbound` and the accepting process.
3. On TCP close, `network/end` reports total bytes sent/received and duration.
4. UDP traffic is aggregated per (pid, 5-tuple) over 10 s windows into one `network/connection` event per window, excluding port 53 (handled by DNS capture).
5. Loopback traffic is emitted with direction `internal` only when `capture.network.include_loopback = true` (default false).
6. IPv6 addresses are emitted in compressed canonical form; IPv4-mapped IPv6 addresses are emitted as IPv4.
7. New listening sockets produce `network/start` with the port and process (used by System Map).

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `network/connection` | connect/accept/UDP window |
| `network/end` | TCP close |
| `network/start` | new listening socket |

## Config
Under `[capture.network]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.network.enabled` | bool | `true` | — |
| `capture.network.include_loopback` | bool | `false` | — |
| `capture.network.udp_window_sec` | int | `10` | 1–300 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
