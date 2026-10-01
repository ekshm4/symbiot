# Tech Spec: Rules Engine

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`symbiot-rules` is a pure library (parse, validate, compile, evaluate) reused by the CLI; `symbiot-pipeline` hosts the runtime (state, alert store = implements `AlertStore`).

## Target layout
- `crates/symbiot-rules/src/parse.rs` — YAML → AST with line numbers in errors
- `crates/symbiot-rules/src/compile.rs` — AST → closure tree; RE2 via `regex` crate; field path resolvers
- `crates/symbiot-rules/src/template.rs` — `{{path}}` rendering
- `crates/symbiot-pipeline/src/detect/engine.rs` — category index, evaluation loop
- `crates/symbiot-pipeline/src/detect/correlate.rs` — windowed counters, LRU
- `crates/symbiot-pipeline/src/store/alerts.rs` — `AlertStore` impl
- `rules/builtin/core.yml` — core rules incl. Odd ports (SYM-NET-0001) and prototype examples as disabled templates

## Proposed changes
### 1. Parser and validator
Full rule-format v1, errors with file:line.

### 2. Compiler/evaluator
Pre-resolved field accessors, short-circuit all/any.

### 3. Correlation
Keyed windows with ring buckets.

### 4. Alert store + dedup
Group key index on open alerts.

### 5. Hot reload
inotify on rule dirs + tool-driven saves.

## Data and contracts
Types come from `crates/symbiot-contracts`; this spec adds no new shared types.

## Testing
Tests run without root against `crates/symbiot-testkit` fakes unless marked `integration-root` (runs in the CI VM with a real kernel).

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `invalid_rule_disabled_visible` | unit |
| 2 | `category_index` | unit |
| 3 | `alert_created_from_template` | unit |
| 4 | `dedup_by_group_key` | unit |
| 5 | `correlation_windows` | unit |
| 6 | `label_candidates_not_labels` | unit |
| 7 | `suppression` | unit |
| 8 | `ml_detector_mapping` | unit |
| 9 | `hot_reload_and_ai_disabled` | unit |
| 10 | `rules_throughput` | benchmark |
| — | `rules_fuzz_parser` | fuzz |

## Rollout / migration
None — new code, no existing data or users.
