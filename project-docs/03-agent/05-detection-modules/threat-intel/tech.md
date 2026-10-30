# Tech Spec: Threat Intel

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `threat_intel`; writes lists through `LookupService::update`, matches using `LookupService::contains`.

## Target layout
- `crates/modules/threat_intel/src/import.rs` — parsers
- `crates/modules/threat_intel/src/feeds.rs` — scheduler + HTTPS fetch (`reqwest` rustls)
- `crates/modules/threat_intel/src/matcher.rs` — event subscriber
- `crates/modules/threat_intel/rules/ioc.yml` — rules

## Proposed changes
### 1. Parsers
Type auto-detect + validation.

### 2. Feeds
Conditional GET, size limit 200 MB.

### 3. Matcher
Per-event checks on relevant fields.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `import_local_file` | unit |
| 2 | `invalid_lines_counted` | unit |
| 3 | `opt_in_feeds` | unit |
| 4 | `event_matching` | unit |
| 5 | `builtin_ioc_rules` | unit |
| 6 | `lookup_tool` | unit |
| 7 | `list_size_cap` | unit |

## Rollout / migration
None — new code, no existing data or users.
