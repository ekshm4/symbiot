# Tech Spec: Encrypted DNS (DoH) Settings

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

*New in the rebuild (see `00-foundation/CHANGES-rebuild.md`).*

## Context
Frontend for `03-agent/09-traffic-and-privacy/doh-enforcement`.

## Target layout
- `app/src/features/views/privacy/DohSettings.tsx` — view

## Proposed changes
### 1. State and form
Status read, resolver/scope/failure form.

### 2. Apply
ActionUI proposal and confirmation text.

## Data and contracts
Uses generated contract types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `state_display` | component |
| 2 | `https_only_custom` | unit |
| 3 | `failure_copy` | component |
| 4 | `apply_via_actionui` | component |
| 5 | `visibility_note` | component |
| 6 | `failing_banner` | component |

## Rollout / migration
None — new code, no existing data or users.
