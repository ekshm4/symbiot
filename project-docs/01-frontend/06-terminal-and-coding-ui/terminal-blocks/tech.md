# Tech Spec: Terminal Blocks

**Product spec:** [product.md](product.md)
**Mode:** greenfield
**Code researched at:** n/a (greenfield)

## Context
`portable-pty` in Rust; xterm.js per block for raw mode; redaction via shared `symbiot-redact` crate.

## Target layout
- `app/src-tauri/src/terminal/pty.rs` — sessions
- `app/src-tauri/src/terminal/osc133.rs` — block segmentation
- `app/src-tauri/src/terminal/shell-integration/` — bash/zsh/fish scripts
- `app/src/features/coding/terminal/` — Block.tsx, Session.tsx, detect.ts

## Proposed changes
### 1. PTY + commands/events per terminal-protocol
—

### 2. Segmentation
—

### 3. Detection + rendering
—

### 4. Redaction
—

## Data and contracts
Types from `app/src/contracts/` (generated from 00-foundation contracts); this spec adds no shared types.

## Testing
Tests use `app/src/testkit` fakes, `mock-agent` and `mock-llm` (never a real Agent or model). Types: `component` = Vitest + React Testing Library, `unit` = Vitest or `cargo test`, `e2e` = Playwright against the built App + mocks, `visual` = Playwright screenshot compare.

| Behavior # | Test name | Type |
|---|---|---|
| 1 | `shell_integration` | component |
| 2 | `block_header` | component |
| 3 | `output_kind_detection` | component |
| 4 | `output_redaction` | component |
| 5 | `fullscreen_programs` | e2e |
| 6 | `block_actions` | component |
| 7 | `failure_hint` | component |

## Rollout / migration
None — new code.
