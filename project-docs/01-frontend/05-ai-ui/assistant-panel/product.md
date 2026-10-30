# Product Spec: Assistant Panel

**Section:** 01-frontend/05-ai-ui · **Spec:** assistant-panel
**Contracts:** app-feature-interface@1.0.0, llm-provider-interface@1.1.0, operator-permissions@1.3.0, tool-api@1.1.0, action-schema@1.0.0
**Decisions:** D-067, D-068 (Proposed)

> New in Pass B (2026-10-02): the global AI assistant, reachable from every screen.

## Summary
One AI assistant available from anywhere in the App: open it with a button, Ctrl J, a question in the search box, or "Ask about this" on any item. It already knows what you are looking at, answers in plain language with evidence, and only ever proposes. Anything that would change the machine becomes a plan you review.

## Problem
v2 of the design scatters the AI across the App: Explain on alert cards, a Copilot rail on Review & label, Operator inside Plans. Nowhere can you simply ask "what is going on?" or "is this normal?". If the agent is what makes Symbiot easy, it has to be one keystroke away on every screen.

## Goals
- Every screen can open the same assistant, with its context already attached
- Answers that a non-specialist understands, backed by evidence the App (not the model) renders
- Works with small local models as well as large ones (D-068)
- Proposes, never acts (P3); data is never instructions (P5)

## Non-goals
- Running actions from the panel (plans go to Plan View)
- Operator-style multi-step investigations (return queue, rank 4)
- Chat history sync or any cloud storage of conversations (P1)

## Behavior
1. The assistant opens and closes from the title-bar "Ask" button, `Ctrl+J`, the first "Ask Symbiot: …" result in the command palette when the query reads as a question, and every "Ask about this" / "Explain" control. It stays open across navigation and shares the right drawer with "Needs you" as two tabs.
2. On open, the current screen and the selected item are attached as context chips (e.g. "Globe · Moscow · 185.220.101.4", ".sysupd (pid 9907)"); each chip can be removed, and "+ Add context" offers @alert, @process, @destination and @machine.
3. The header shows the role chip "Copilot · suggests only" and a `ModelBadge`; when the routed model is cloud, the badge is amber, names the provider and reads "sends redacted text".
4. An answer renders the model's plain-text sentences first, then an "Evidence" card built by the App from the tool results and validated `AnswerEnvelope.evidence_refs` (key: value rows linking to the right screen); model text is always shown escaped, never as HTML or markdown.
5. When the envelope carries a plan draft, the panel shows a plan card (steps, what will change, how to undo) whose only action is "Review plan", which opens Plan View; the panel has no control that executes anything.
6. When an answer used captured content that `prompt-injection-defense` flagged, a note reads "Based on captured data — treated as data, not instructions."
7. With an empty conversation, three suggested questions for the current screen are shown (e.g. Home: "What needs me today?", Globe: "Is anything talking somewhere unusual?", Modules: "Which failing check matters most?").
8. With no model configured, the panel shows "Add a model to ask questions — everything else works without AI" and an "Add a model" button; no other screen changes.
9. Answers stream; "Stop" or `Esc` cancels within 1 s; errors show a plain message with "Try again"; when the Agent is offline the answer is labeled "using cached data".
10. Each answer has "Was this helpful?" thumbs; the vote is stored only on this machine with the AI activity record (`AiService.onActivity`) and shown in the AI activity view.

## Plain-language layer
- Empty: "Ask anything about this machine. I can explain and suggest — I never change anything without you."
- No model: "Add a model to ask questions — everything else works without AI."
- Plan card footer: "Nothing happens until you review and confirm this plan."

## Technical layer (Pro view)
Pro shows the tools the assistant called, their arguments and timings, the model, the tool strategy chosen by the model adapter (native, constrained, prompted, none) and token counts.

## Agent tools called
None directly. The assistant uses `AiService.ask` (02-backend/02-ai-engine), which calls read tools under the Copilot role.

## Services used
- `AiService.ask`, `AiService.cancel` (02-backend/02-ai-engine)
- `ActionUI.propose` (01-frontend/04-action-confirm-ui) with the plan draft, for "Review plan" (it opens Plan View; nothing runs)
- `Navigator.go` (01-frontend/01-ui-shell) for evidence links

## Provides to other sections
- `Assistant.open({context})`, used by "Ask about this" and "Explain" controls on every screen.

## Palette commands
- "Ask Symbiot: <question>" (shown first when the query reads as a question)
- "Open assistant" (`Ctrl+J`)

## Settings
| Key (app.toml) | Type | Default | Limits |
|---|---|---|---|
| `ui.assistant.shortcut` | string | `Ctrl+J` | a free shortcut |
| `ui.assistant.width_px` | int | `420` | 360–720 |

## Performance budget
Opening the panel < 100 ms; first token shown < 1.5 s with a local 1–3B model on the reference laptop (spike S8 measures this).

## Security and privacy notes
P3: no execute control exists in the panel. P5: model text is escaped; captured content is shown as data. P1: conversations stay on this machine. P6: the privacy guard redacts before any cloud route.

## Design references
- Design: `15-design/versions/` (assistant added in the v2 follow-up prompt `prompts/design/claude-design-assistant.md`)
- Components: `Panel`, `Tabs`, `ModelBadge`, `PlanView` (card variant), `KeyValueList`, `EmptyState`
- States to design: empty, streaming, answer with evidence, plan card, flagged data, no model, cloud model, error, offline
- Tokens: `00-foundation/design/design-tokens.md`

## Open questions
None.
