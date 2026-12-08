# Tech Spec: DNS Watch

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `dns_watch`, pure userspace, subscribes to `dns/*`.

## Target layout
- `crates/modules/dns_watch/src/dga.rs` — features + bigram model (trained offline by us on public benign lists, shipped as data)
- `crates/modules/dns_watch/src/typo.rs` — BK-tree over targets, confusables via `unicode-security`
- `crates/modules/dns_watch/src/beacon.rs` — per (pid, domain) interval stats
- `crates/modules/dns_watch/data/` — psl, top domains, bigram model, allowlist
- `crates/modules/dns_watch/rules/dns.yml` — rules

## Proposed changes
### 1. DGA
Deterministic scorer with golden tests.

### 2. Typosquat
BK-tree + confusables.

### 3. Beaconing/NX
Streaming stats with bounded maps.

### 4. Rules + tools
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `dga_scoring` | unit |
| 2 | `typosquat_detection` | unit |
| 3 | `nxdomain_storm` | unit |
| 4 | `beaconing_detection` | unit |
| 5 | `allowlist_respected` | unit |
| 6 | `explain_domain_tool` | unit |
| 7 | `quiet_day_no_alerts` | unit |

## Rollout / migration
None — new code, no existing data or users.
