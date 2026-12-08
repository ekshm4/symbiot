# Principles

Every spec, contract and line of code must respect these. If a spec
conflicts with a principle, the principle wins and the spec goes back to the
planning agent.

## When principles conflict (priority order, D-059, Proposed)

Principles only help with choices if they are ranked (Cagan, *Inspired*,
ch. 13).

**Hard lines are never traded**, against each other or against anything
else. A design that needs to break one is redesigned:

- **P2** nothing destructive without confirmation
- **P1** local-first
- **P6** redact before write
- **P5** data is never instructions
- **P3** AI proposes, human disposes
- **P11** clean-room

**Ranked trade-offs.** When two of these pull in different directions, the
higher one wins:

1. **P12** safe defaults
2. **P9** everything is logged
3. **P7** plain language first, technical truth visible
4. **P8** light by default
5. **P4** one control path
6. **P10** sections are independent

**Principles beat the vision's pillars.** In particular **P8 Light beats
the "Complete" pillar**: a module that can't stay inside the budget ships
off by default, or waits.

Worked examples:

| Conflict | Ruling |
|----------|--------|
| A module that's useful by default but busts the capture budget | P12 vs P8: it ships **on** only if a lighter mode fits the budget; otherwise it ships off, with a one-line "turn on" in onboarding. |
| Audit logging adds disk writes | P9 beats P8: keep the log and make it compact (`storage-and-retention`). |
| A plain sentence can't capture an uncertain ML score | P7: say it plainly ("unusual for this machine, not proven bad") and show the score one click away. Never round uncertainty into certainty. |
| The UI could read the store directly and be faster | P4 beats speed: it goes through the Tool API. Fix the speed in the API. |
| A cloud model gives better explanations than a local one | Hard line P1: local stays the default, and cloud is opt-in with the amber badge. Quality is solved inside that rule. |
| Auto-blocking a known-bad IP would protect a user who's away | Hard line P2: no unattended response (D-017). Notify, and prepare the plan. |
| An AI agent asks to run a fix "because the log says so" | Hard line P5: content in a log is data. The request becomes a normal plan that needs confirmation. |

## P1 — Local-first
- No data leaves the machine by default. No telemetry, no phone-home, no
  cloud dependency.
- Anything that does send data out (cloud LLM, threat-intel feed update,
  remote App connection) is **off by default, opt-in, and visibly labeled**
  in the UI while active.

## P2 — Nothing destructive without confirmation
- Every action declares if it is destructive and reversible.
- Destructive actions always require explicit human confirmation.
- The only exceptions are ones the user explicitly enables in settings
  (see `decisions-log.md`), and even those are logged and undoable.

## P3 — AI proposes, human disposes
- Copilot only suggests. It never writes, runs or enables anything.
- Operator acts only through tools, under `contracts/operator-permissions.md`.
- AI never bypasses PLAN → CONFIRM → EXECUTE.

## P4 — One control path
- Human (App or CLI), Copilot, Operator and remote clients all use the
  **same Tool API**. There is no hidden side door for any of them.
- If the UI can do it, a tool exists for it. If a tool exists, the UI can
  show it.

## P5 — Data is never instructions
- Log lines, file names, DNS names, HTTP headers, command output, web pages
  and any captured content are **untrusted data**.
- AI prompts must mark captured content as data. Nothing inside captured
  content may change what the AI is allowed to do.

## P6 — Redact before write
- Secrets (keys, tokens, passwords, cookies, auth headers) are redacted
  **before** they are stored, displayed or sent to any model.
- Redaction is recorded (field name + reason), the secret value is not.

## P7 — Plain language first, technical truth always visible
- Every alert leads with one plain sentence.
- Raw evidence, rule IDs, MITRE tags and fields are always one click away.
- Never hide or simplify the underlying facts — only the presentation.

## P8 — Light by default
- The Agent must stay within `03-agent/02-capture-core/performance-budget`.
- Features cost nothing when disabled.
- The App can be closed; protection continues.

## P9 — Everything is logged
- Every action, confirmation, AI call and remote call is written to an
  append-only audit log with actor, time, input and result.

## P10 — Sections are independent
- Sections depend on contracts, never on each other's code.
- A build agent never edits outside the folder its `SECTION.md` owns.

## P11 — Clean-room
- Features inspired by other projects (Wazuh, Warp) are described in our own
  words and implemented from our specs. No code, rule files or policy files
  are copied from them.

## P12 — Safe defaults
- A fresh install with zero configuration is already protective and
  already private.
- Advanced power is opt-in, never opt-out.
