# Tech Spec: Hop-Path Routes (opt-in)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Runs as a low-priority task in the pipeline, triggered by first sightings in the known-destinations cache. Uses a raw socket, which the Agent already holds via CAP_NET_ADMIN; no new capability.

## Target layout
- `crates/symbiot-pipeline/src/routes/mod.rs` — `RouteProber` queue, rate limiter, skip conditions
- `crates/symbiot-pipeline/src/routes/probe.rs` — UDP/ICMP TTL probing with 30-hop cap and per-hop timeout
- `crates/symbiot-pipeline/src/routes/judge.rs` — country chain collapse and `unusual` rule
- `crates/symbiot-pipeline/src/tools/routes.rs` — `routes.*` tools

## Proposed changes
### 1. Queue and limits
First-sighting trigger, refresh window, global rate limit, skip conditions.

### 2. Probe engine
TTL-stepped probes, hop collection, local geo/ASN mapping.

### 3. Judgement and storage
Country chain, unusual rule, write onto the destination record.

### 4. Controls
Config gating, status field, tools, audit.

## Data and contracts
Adds optional `destination.route.hops[] {ip, country, asn}`, `destination.route.countries` and `destination.route.unusual` to `event-schema.md` 1.1.0 (additive, only present when enabled).

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `disabled_sends_nothing` | integration-root |
| 2 | `probe_once_per_destination` | unit |
| 3 | `rate_limit_and_label` | integration-root |
| 4 | `hops_geo_local_only` | unit |
| 5 | `unusual_route_rule` | unit |
| 6 | `skip_conditions` | unit |
| 7 | `human_only_toggle_audited` | unit |

## Rollout / migration
None — new code, no existing data or users.
