# Tech Spec: Local Transparent Proxy

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`symbiot-proxy` built on tokio + hyper; transparent redirect via nft `redirect to :port` with original destination from `SO_ORIGINAL_DST`.

## Target layout
- `crates/symbiot-proxy/src/listener.rs` — accept, original dst
- `crates/symbiot-proxy/src/sniff.rs` — ClientHello SNI parse
- `crates/symbiot-proxy/src/http.rs` — HTTP/1.1 + h2 handling
- `crates/modules/traffic/src/redirect.rs` — nft rules via symbiot-nft, cgroup matching
- `crates/modules/traffic/src/supervise.rs` — fail-open watchdog

## Proposed changes
### 1. Redirect management
—

### 2. Proxy core
—

### 3. Fail-open
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `per_app_redirect` | integration-root |
| 2 | `quic_fallback` | integration-root |
| 3 | `tls_passthrough_metadata` | unit |
| 4 | `plain_http_parsed` | unit |
| 5 | `fail_open` | unit |
| 6 | `own_traffic_excluded` | unit |

## Rollout / migration
None — new code, no existing data or users.
