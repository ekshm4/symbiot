# Tech Spec: DNS Watch

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/05-detection-modules/dns-watch`.

## Target layout
- `app/src/features/module-details/dns/DnsWatch.tsx` — view
- `app/src/features/module-details/dns/Beacon.tsx` — dot timeline

## Proposed changes
### 1. List and why
List and explanation panel.

### 2. Allow and beaconing
ActionUI proposal and timeline.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `list_fields` | component |
| 2 | `why_breakdown` | component |
| 3 | `allow_via_actionui` | component |
| 4 | `beacon_timeline` | component |
| 5 | `filters` | component |

## Rollout / migration
None — new code, no existing data or users.
