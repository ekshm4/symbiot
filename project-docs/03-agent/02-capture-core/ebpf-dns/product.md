# Product Spec: DNS Capture

**Section:** 03-agent/02-capture-core · **Spec:** ebpf-dns
**Contracts:** event-schema@1.0.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Capture every DNS question and answer with the program that asked, including queries sent to the local systemd-resolved stub.

## Problem
DNS reveals where a program intends to connect before it connects — the basis for DGA, typosquat and beaconing detection.

## Goals
- UDP and TCP port 53 queries and responses
- Process attribution even through the local stub resolver
- Parsed question, type, rcode, answers

## Non-goals
- DoH/DoT content from third-party apps (encrypted; out of scope — DoH enforcement in 03-agent/09 gives visibility when enabled)
- mDNS/LLMNR

## Behavior
1. A query sent by a process to any resolver on port 53 produces `dns/protocol` with `dns.question.name`, `dns.question.type` and the process.
2. The matching response (same id, 5-tuple, within 5 s) updates the event pair with `dns.response_code` and `dns.resolved_ip` as a second `dns/info` event linked by `network.community_id`.
3. Queries to `127.0.0.53` are attributed to the original asking process, not to systemd-resolved.
4. Malformed DNS packets are dropped with a counter and never crash the parser (fuzzed).
5. Payload reads are capped at 512 bytes per packet in the BPF program.

## Plain-language layer
- None (no user-facing text).

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
| event.category / type | When |
|---|---|
| `dns/protocol` | question |
| `dns/info` | answer |

## Config
Under `[capture.dns]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `capture.dns.enabled` | bool | `true` | — |
| `capture.dns.upstream_dedupe` | bool | `true` | hide resolved's own upstream copy of the same query |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
