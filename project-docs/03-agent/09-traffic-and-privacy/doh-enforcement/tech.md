# Tech Spec: DNS-over-HTTPS Enforcement

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Forwarder using `hickory-server` + `reqwest` (rustls, HTTP/2).

## Target layout
- `crates/modules/traffic/src/doh/forwarder.rs` — server
- `crates/modules/traffic/src/doh/redirect.rs` — nft rules

## Proposed changes
### 1. Forwarder
—

### 2. Redirect + failure policy
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `forwarder_starts` | unit |
| 2 | `redirect_scopes` | integration-root |
| 3 | `visibility_preserved` | unit |
| 4 | `failure_policy` | unit |
| 5 | `killswitch_allowlist_sync` | unit |

## Rollout / migration
None — new code, no existing data or users.
