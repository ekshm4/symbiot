# Tech Spec: DNS Capture

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
kprobe on `udp_sendmsg`/`udp_recvmsg` (port 53) and `tcp_sendmsg` (port 53) copying up to 512 bytes; userspace parser with `hickory-proto`.

## Target layout
- `crates/symbiot-capture-ebpf/src/dns.rs` — payload capture
- `crates/symbiot-capture/src/dns/mod.rs` — reader, query/response matcher
- `crates/symbiot-capture/src/dns/parse.rs` — wire parsing

## Proposed changes
### 1. BPF payload copy
Filter on dport/sport 53 in kernel.

### 2. Matcher
(txid, 5-tuple) table with 5 s TTL.

### 3. Upstream dedupe
Suppress resolved→upstream duplicates when the stub query was already seen.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `dns_query_event` | integration-root |
| 2 | `dns_response_linked` | unit |
| 3 | `stub_attribution` | integration-root |
| 4 | `parser_fuzz_safe` | fuzz |
| 5 | `payload_cap` | unit |
| — | `fuzz_dns_parser_10m_iterations` | fuzz |

## Rollout / migration
None — new code, no existing data or users.
