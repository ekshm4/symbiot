# Product Spec: Local Transparent Proxy

**Section:** 03-agent/09-traffic-and-privacy · **Spec:** local-proxy
**Contracts:** module-interface@1.1.0, proxy-policy-format@1.0.0, event-schema@1.0.0
**Decisions:** —

## Summary
Route chosen apps' web traffic through a local proxy transparently (no app settings), passing TLS through untouched unless interception is enabled for that app.

## Problem
Traffic inspection and privacy policies need to sit in the path of an app's requests without asking the user to configure proxies.

## Goals
- Per-app transparent redirection
- HTTP/1.1 + HTTP/2 plain parsing
- TLS passthrough with SNI extraction
- Fail-open on proxy failure

## Non-goals
- QUIC/HTTP3 interception (UDP 443 is blocked for enabled apps so they fall back to TCP; documented)
- System-wide interception by default

## Behavior
1. Enabling an app (`traffic.enable_app {match}`) adds nftables redirect rules for TCP 80/443 from that app's cgroup (systemd user scope match) or, if no scope match exists, for the user's uid with a clear notice.
2. For enabled apps, UDP 443 is rejected so apps fall back to TCP (documented as the QUIC limitation).
3. Without interception, TLS connections pass through byte-for-byte; the proxy records SNI, IP, port, bytes and duration only.
4. Plain HTTP requests are parsed; method, host, path, status, sizes and headers (redacted) are recorded.
5. If the proxy crashes or stops, redirect rules are removed within 2 s so apps keep working (fail-open) and an `agent/error` is emitted.
6. Symbiot's own traffic (feeds, pairing) is never redirected.

## Plain-language layer
- "Symbiot is now watching Chrome's web traffic. Encrypted content stays private unless you turn on deep inspection."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
| Tool | Effect | Reversible | Actors |
|---|---|---|---|
| `traffic.enable_app` | write | yes | human, remote_human, operator |
| `traffic.disable_app` | write | yes | human, remote_human, operator |
| `traffic.list_apps` | read | — | human, remote_human, copilot, operator, coding_agent, remote_operator (if enabled) |

## Events and alerts produced
| event.category / type | When |
|---|---|
| `web/access` | each request or TLS connection |
| `agent/error` | proxy failure |

## Config
Under `[modules.traffic]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `apps` | [{name, match}] | `[]` | max 50 |
| `listen_port` | int | `47080` | 1024–65535 |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
