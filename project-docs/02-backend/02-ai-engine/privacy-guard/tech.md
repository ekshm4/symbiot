# Tech Spec: Privacy Guard

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Rust redactor (reuse patterns from the Agent's redaction crate via a shared crate dependency `symbiot-redact`, read-only).

## Target layout
- `app/src-tauri/src/ai/guard.rs` — —

## Proposed changes
### 1. Redaction
—

### 2. Masking
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `cloud_redaction` | component |
| 2 | `badges_everywhere` | component |
| 3 | `optional_host_masking` | component |
| 4 | `prompt_audit_optional` | component |
| 5 | `status_badge_link` | component |

## Rollout / migration
None — new code.
