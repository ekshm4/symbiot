# Changes in Pass B: assistant everywhere, model-adaptive AI, design handoff (2026-10-02)

## New

- **`01-frontend/05-ai-ui/assistant-panel`** (10 behaviors). The global
  assistant: Ask button, `Ctrl+J`, questions in `Ctrl+K`, "Ask about this" on
  any item, context chips, App-rendered evidence, plan cards that only open
  Plan View (D-067).
- **`02-backend/02-ai-engine/model-adapter`** (10 behaviors). The agent adapts
  to the model (D-068):
  - a probe and capability profile per model
  - four tool strategies: native, constrained JSON, prompted text, none
  - small-model tool narrowing
  - validate → repair → degrade
  - an `AnswerEnvelope` that the App renders
  - Explain templates
  - a local eval suite
- **`15-design/`**: the Claude Design files and their handoff (D-069).
  - `versions/symbiot-desktop-v1.html`, `v2.html`
  - `SCREEN-MAP.md`: screen → specs → increment → status
  - `DESIGN-LOG.md`
  - `README.md`: the adoption loop
- **`prompts/design/`**: `claude-design-refine.md` (made v2),
  `claude-design-palette.md`, `claude-design-v2-fixes.md`,
  `claude-design-assistant.md`, and `design-to-specs.md` (adopts a new
  design version).
- **Decisions D-067 to D-070** (Proposed): global assistant, model-adaptive
  AI, design handoff, color roles.

## Changed

- `llm-provider-interface` → **1.1.0** (additive §6: `ModelProfile`,
  `ToolStrategy`, `AnswerEnvelope`). Models without native tools are no
  longer excluded.
- `02-backend/02-ai-engine/llm-providers` behavior 4 refreshed for D-068
  (same test name).
- `00-foundation/mocks/mock-llm.md`: a `--profile tiny` mode (no native
  tools, loose JSON) to test the strategies.
- `00-foundation/design/design-tokens.md`: the proposed D-070 roles are noted
  (values unchanged until accepted).
- `20-increments/`:
  - the assistant panel goes into increment 1, except its plan card
    (behavior 5), which goes into increment 2
  - the model adapter goes into increment 1
  - `copilot` behavior 6 moves to increment 1 and behavior 5 to increment 2;
    behaviors 1–4 stay in queue group 4
- [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md): S8 now also tests the adapter
  strategies with a 1B model.
- `prompts/build/build-kickoff-increment.md`: names the newest design version
  as the visual reference.
- `AGENTS.md`, `prompts/README.md`: new task rows and prompts.
- `tools/docs/check_docs.py` and `gen_docs.py`: `15-design` included.
- Test Tracker: the 20 new tests are added, with increment tags.
