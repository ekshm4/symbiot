# Tech Spec: Model Adapter

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
Sits between `ai-runtime` and the provider adapters. Ollama supports schema-constrained output through its `format` parameter (a JSON schema). llama.cpp supports GBNF grammars. Hosted APIs offer native tool calling. The adapter hides these differences behind one `run` call.

## Target layout
- `app/src-tauri/src/ai/adapter/profile.rs` — probe and `ModelProfile`
- `app/src-tauri/src/ai/adapter/strategy/{native,constrained,prompted,none}.rs`
- `app/src-tauri/src/ai/adapter/narrow.rs` — per-turn tool subset and schema flattening
- `app/src-tauri/src/ai/adapter/envelope.rs` — `AnswerEnvelope` decode, validate, repair
- `app/src-tauri/src/ai/adapter/templates/` — deterministic explain templates
- `tools/ai-eval/` — `symbiot-ai eval` fixture suite

## Proposed changes
### 1. Profile and probe
Ask for one tool call and one schema-constrained object; time the replies; read the context size from the provider when it reports one.

### 2. Strategies
One trait, four implementations; fall back in the order native → constrained → prompted → none.

### 3. Narrowing, validation and repair
JSON Schema 2020-12 validation, then a single repair turn.

### 4. Envelope and templates
The App renders; the model only writes sentences.

### 5. Eval harness
Fixtures from `00-foundation/mocks/fixtures.md` (`sysupd_exfil`, `ssh_bruteforce`, `quiet_day`, `destinations_mix`).

## Data and contracts
Defines `ModelProfile`, `ToolStrategy` and `AnswerEnvelope` in `llm-provider-interface` 1.1.0 §6 (additive).

## Testing
Tests use `mock-llm` with its `--profile tiny` mode (no tools, loose JSON) and its normal mode. Types: `unit` = `cargo test`, `component` = Vitest + React Testing Library, `e2e` = Playwright against the built App + mocks.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `probe_records_profile` | unit |
| 2 | `strategy_selection_by_profile` | unit |
| 3 | `small_model_tool_narrowing` | unit |
| 4 | `validate_repair_then_fallback` | unit |
| 5 | `envelope_or_app_built_evidence` | unit |
| 6 | `app_owns_presentation` | component |
| 7 | `context_fitting_headroom` | unit |
| 8 | `explain_templates_without_model` | unit |
| 9 | `eval_scores_gate_roles` | unit |
| 10 | `strategy_never_widens_access` | unit |

## Rollout / migration
None — new code. `llm-providers` behavior 4 is refreshed to route models without native tools here instead of excluding them.
