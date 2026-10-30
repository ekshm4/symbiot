# Tech Spec: Redaction

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Pure-Rust crate `symbiot-redact` used by capture, pipeline, executor and traffic sections through the `Redactor` trait. Uses the `regex` crate with a single `RegexSet` pre-filter.

## Target layout
- `crates/symbiot-redact/src/lib.rs` — `RedactorImpl`
- `crates/symbiot-redact/src/patterns.rs` — built-in patterns (written by us, clean-room)
- `crates/symbiot-redact/src/headers.rs` — header-name rules
- `crates/symbiot-redact/tests/corpus/` — secret + clean corpora (synthetic values only)

## Proposed changes
### 1. Pattern engine
RegexSet prefilter then per-pattern replace.

### 2. Structured redaction
Walk JSON by known sensitive paths + name heuristics.

### 3. Corpus + CI gate
Accuracy thresholds enforced in tests.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `header_redaction` | unit |
| 2 | `pattern_redaction` | unit |
| 3 | `env_name_redaction` | unit |
| 4 | `redaction_recorded_not_stored` | unit |
| 5 | `custom_rules` | unit |
| 6 | `corpus_accuracy` | unit |
| 7 | `redaction_speed` | benchmark |

## Rollout / migration
None — new code, no existing data or users.
