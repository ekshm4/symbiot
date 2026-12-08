# Product Spec: DNS-over-HTTPS Enforcement

**Section:** 03-agent/09-traffic-and-privacy · **Spec:** doh-enforcement
**Contracts:** module-interface@1.1.0, proxy-policy-format@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
Optionally send DNS lookups from chosen apps (or the whole machine) through an encrypted DNS-over-HTTPS resolver, while still seeing every lookup locally.

## Problem
Plain DNS leaks browsing to the network; the prototype's Chrome policy includes "force DoH resolver".

## Goals
- Local DoH forwarder
- Per-app or system-wide redirect of port 53
- Visibility preserved (DNS events still emitted)

## Non-goals
- Blocking apps' own built-in DoH (visible as HTTPS only)
- Running a filtering DNS blocklist (later)

## Behavior
1. Enabling DoH starts a forwarder on 127.0.0.2:53 (UDP+TCP) that resolves via the configured DoH URL.
2. Scope `apps` redirects port-53 traffic from enabled app cgroups to the forwarder; scope `system` redirects all port-53 egress except the forwarder's own.
3. Every forwarded query still produces `dns/protocol` events with the asking process.
4. If the DoH upstream is unreachable for 30 s, behavior follows `on_failure`: `fail_open` (default: fall back to the original resolver with a WATCH event) or `fail_closed`.
5. Enabling adds the DoH resolver IP to the Kill Switch allowlist automatically.

## Plain-language layer
- "Your DNS lookups now go through an encrypted resolver (<name>). Your network provider can't see which sites you look up."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `privacy.set_doh` | write | yes | human, remote_human, operator |
| `privacy.doh_status` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `dns/protocol` | forwarded queries |
| `dns/info` | upstream failure |

## Config
Under `[modules.traffic]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `doh.enabled` | bool | `false` | — |
| `doh.url` | string | `https://1.1.1.1/dns-query` | https only |
| `doh.scope` | enum apps|system | `apps` | — |
| `doh.on_failure` | enum fail_open|fail_closed | `fail_open` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
