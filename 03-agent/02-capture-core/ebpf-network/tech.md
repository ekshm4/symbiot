# Tech Spec: eBPF Network Capture

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
fentry/kprobe on `tcp_connect`, `inet_csk_accept` return, `tcp_close`, `inet_listen`, and `udp_sendmsg`/`udp_recvmsg` with per-CPU aggregation maps.

## Target layout
- `crates/symbiot-capture-ebpf/src/network.rs` — BPF programs + aggregation maps
- `crates/symbiot-capture/src/network/mod.rs` — loader + reader
- `crates/symbiot-capture/src/network/flows.rs` — UDP window flush, TCP flow table for byte totals
- `crates/symbiot-capture/src/network/decode.rs` — records → Event, community_id computation

## Proposed changes
### 1. TCP hooks
Prefer fentry when BTF supports it, fall back to kprobes.

### 2. UDP aggregation
Per-CPU hash keyed by (tgid, 5-tuple); userspace flushes every window.

### 3. Decode
Include `network.community_id` (v1 hash).

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `tcp_connect_event` | integration-root |
| 2 | `tcp_accept_event` | integration-root |
| 3 | `tcp_close_bytes` | unit |
| 4 | `udp_aggregation` | unit |
| 5 | `loopback_filtered` | unit |
| 6 | `ip_canonical_form` | unit |
| 7 | `listen_event` | unit |
| — | `connect_storm_2000_per_sec` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
