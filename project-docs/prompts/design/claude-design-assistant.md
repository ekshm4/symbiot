# Claude Design — global AI assistant

**Serves:** design: `01-frontend/05-ai-ui/assistant-panel` (D-067) and the visible parts of `02-backend/02-ai-engine/model-adapter` (D-068)
**Inputs:** the v2 file in the Symbiot Desktop Claude Design project
**Outputs:** v2 with the assistant on every screen, edited in place, plus a change list
**Gate:** Ek reviews; then a new copy goes to `15-design/versions/` and `15-design/SCREEN-MAP.md` is updated

```
Edit the existing "v2" design only. Do not create a new file, page, version or
duplicate. Add a global AI assistant that is available from every screen. Keep
everything else as it is.

ENTRY POINTS (every screen)
1. Title bar: an "Ask" button with a small sparkle icon, left of the
   notifications bell. Tooltip "Ask Symbiot · Ctrl J".
2. Keyboard: Ctrl J opens or closes the assistant.
3. Ctrl K search: when the text reads like a question, the first result is
   "Ask Symbiot: <question>".
4. Contextual: a small sparkle "Ask about this" icon button on hover for alert
   cards, table rows (Event stream, Deep inspection, Audit log, Review & label),
   Globe destinations, Services tree nodes, plan steps and failing checks.
   Existing "Explain" buttons open the assistant with that item attached.

ASSISTANT PANEL
- A right-side drawer, 420px wide and resizable, that stays open while the user
  moves between screens. It shares the drawer with "Needs you" as two tabs:
  "Needs you" | "Assistant". It can expand to full width.
- Header: "Symbiot Assistant", role chip "Copilot · suggests only", model badge
  "LOCAL · llama-3.2-1b" (teal). If a cloud model is on: an amber badge with the
  provider name and "sends redacted text".
- Context chips under the header show what it is looking at, e.g.
  "Globe · Moscow · 185.220.101.4" and ".sysupd (pid 9907)". Each chip can be
  removed; "+ Add context" offers @alert, @process, @destination and @machine.
- Answers: a plain-language answer first (2–4 sentences), then an "Evidence" card
  of key: value facts with links that jump to the screen, then "Was this helpful?"
  thumbs. Evidence cards, tables and links look like the App's own components,
  because the App draws them, not the model.
- When it suggests a change, it shows a PLAN CARD (steps, "what will change",
  "how to undo") with "Review plan" (teal), which opens Plans. It never runs
  anything itself.
- When the answer came from untrusted data (a log line, a domain, a header), show
  a small note: "Based on captured data — treated as data, not instructions."
- Small-model note: when the model can't use tools, show a quiet line under the
  answer: "Symbiot gathered the facts; the model wrote the summary."
- Suggested questions for the current screen when the conversation is empty, e.g.
  Home: "What needs me today?"; Globe: "Is anything talking somewhere unusual?";
  Modules: "Which failing check matters most?"
- Composer at the bottom: a text field, a context button, and Send (teal). While
  answering: Stop.
- Link at the bottom: "See all AI activity" (opens the AI activity log).

MODEL SETTINGS (small addition)
On each model row, show "Works with Symbiot" scores per job (e.g. Explanations
82 · Questions 64 · Plans 38 — not used for plans) and the tool mode ("native
tools" / "structured" / "text protocol" / "facts gathered by Symbiot").

STATES
- No model: "Add a model to ask questions — everything else works without AI"
  with "Add a model".
- Streaming, error, and offline Agent (answers say they use cached data).

DESIGN
Use the existing v2 tokens. The assistant uses teal (brand) for its accents, and
pink only if it is discussing an Act now item. Show it on Home, Globe and Plans at
least, in dark and light.

When done, list what was added on each screen and confirm that nothing else changed.
```
