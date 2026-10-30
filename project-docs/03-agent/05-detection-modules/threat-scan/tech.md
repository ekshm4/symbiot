# Tech Spec: Threat Scan (malware and rootkits)

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Module `threat_scan`. YARA via the `yara-x` crate (BSD-3, native Rust). ClamAV via the clamd INSTREAM protocol.

## Target layout
- `crates/modules/threat_scan/src/lib.rs` — Module impl
- `crates/modules/threat_scan/src/exec_hook.rs` — process/start subscriber
- `crates/modules/threat_scan/src/yara.rs` — compiler + scanner pool
- `crates/modules/threat_scan/src/clamd.rs` — client
- `crates/modules/threat_scan/src/rootkit/` — one file per check
- `crates/modules/threat_scan/rules/malware.yml` — rules
- `crates/modules/threat_scan/yara-starter/` — small starter rules written by us (EICAR test, common miner strings)

## Proposed changes
### 1. Exec hook
Dedup by hash.

### 2. YARA engine
Compile once, scan in pool.

### 3. Rootkit checks
Each check pure + testable with fake /proc roots.

### 4. Tools and rules
—

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `exec_hash_check` | unit |
| 2 | `exec_yara_scan` | unit |
| 3 | `clamd_optional` | unit |
| 4 | `rootkit_checks` | unit |
| 5 | `rootkit_schedule` | unit |
| 6 | `builtin_malware_rules` | unit |
| 7 | `yara_rules_validated` | unit |
| — | `eicar_detected_by_starter_rules` | integration |

## Rollout / migration
None — new code, no existing data or users.
