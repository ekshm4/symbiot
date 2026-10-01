# Tech Spec: Threat Scan Results

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/05-detection-modules/threat-scan` (Wazuh rootcheck + malware detection equivalent).

## Target layout
- `app/src/features/module-details/threats/ThreatScan.tsx` — view
- `app/src/features/module-details/threats/Rootkit.tsx` — rootkit panel

## Proposed changes
### 1. Engines and findings
Status and list with actions.

### 2. Scans and rules
On-demand scans, rootkit check, YARA import.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `engines_plain_status` | component |
| 2 | `findings_actions` | component |
| 3 | `scan_path_and_process` | component |
| 4 | `rootkit_results` | component |
| 5 | `yara_errors_lines` | component |
| 6 | `empty_state` | component |

## Rollout / migration
None — new code, no existing data or users.
