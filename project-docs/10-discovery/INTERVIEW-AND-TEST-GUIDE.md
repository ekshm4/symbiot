# Interview and Test Guide

**Status:** Draft v0 · 2026-10-01

There are three kinds of session. Each one has a script, so every session
can be compared with the others. Cagan calls testing ideas with real users
"probably the single most important" skill for a product person
(*Inspired*, ch. 22). The founder runs every session; it isn't delegated.
A second person takes notes when possible.

| Session | When | Length | Prototype? | Output |
|---------|------|--------|------------|--------|
| A. Problem interview | weeks 1–3 | 30 min | no | a story, the current workaround, the emotion |
| B. Prototype test (usability + value) | weeks 3–7, rounds of 5 people | 45 min | L0 | task scores, value scores, quotes |
| C. Buyer interview (team lead) | weeks 1–7 | 30 min | optional | buying process, budget, must-haves |

Notes use `templates/session-notes.md`. Every session gets an anonymous ID
(C01-A, C01-B1…). Quotes are copied word for word.

---

## 1. Rules for every session

- **Ask about the past, not the future.** "Tell me about the last
  time…", never "Would you use…?". People are bad at predicting their own
  behavior.
- **Watch what they do more than what they say** (ch. 22). Opinions about
  colors and layout are noise unless the person is a designer.
- **Stay quiet.** When they struggle, count to ten before saying anything.
  Never rescue them, never explain the screen.
- **Don't sell.** If you catch yourself pitching, stop and ask a question.
- **Say three things at the start of every prototype test:**
  1. this is an early prototype, not a real product
  2. you can't hurt my feelings
  3. we're testing the prototype, not you; you can't fail
- **Consent:** ask before recording; explain where notes go. See
  `CHARTER-USERS.md` §6.

## 2. Session A: problem interview (30 min, no prototype)

1. **Warm-up (3 min):** what do you work on? Which Linux machines do you
   look after?
2. **The last time (10 min):** "Tell me about the last time you worried
   something was wrong on one of your machines."
   - What did you notice first?
   - What did you do, step by step? (ask them to show you the commands or
     tools if they can)
   - How long did it take? How did it end?
   - **How did it feel?** (listen for anger, fear, embarrassment: the
     Irrational signal)
3. **Today's tools (5 min):** what do you use now to watch or protect your
   machines? What do you hate about it? Why did you stop using anything
   you've tried before?
4. **Trust (4 min):** what would a security tool on your machine need to
   show you before you'd trust it? Would you install a background service
   that runs as root from a new developer? What would change your answer?
5. **Data (3 min):** would you send your machine's activity to a cloud
   service for analysis? Why or why not? (tests H6, local-first as a
   reason to choose)
6. **AI agents (3 min, H3):** do you use AI coding agents or MCP tools that
   run commands on your machines? Have you ever wondered what they did?
7. **Close (2 min):** who else should I talk to? Can I show you an early
   prototype in a few weeks?

**Never mention Symbiot's features in session A.** If they ask, say "I'll
show you in a few weeks; today I want to learn how you do it now."

## 3. Session B: prototype test (45 min, L0 prototype)

### 3.1 Before the prototype (5 min)

- **The empty start.** Ask them to show you, on their own machine, how
  they would check right now whether it's talking to anything strange.
  This is the only chance to see their thinking before the prototype
  shapes it (ch. 22).

### 3.2 First impression (3 min)

- Show the L0 landing screen for 10 seconds, then hide it. Ask: "What is
  this? What would it do for you? Who is it for?"
- Record their exact words. This tests the positioning in
  `OPPORTUNITY-ASSESSMENT.md` Q1.

### 3.3 Tasks (25 min)

Read each task as written. Don't use screen names. Score each one:

- **✔ done**: completed alone
- **~ struggled**: hesitated or took a wrong path, then finished
- **✖ gave up**: or would have left for another tool

| # | Task (read aloud) | Screens it exercises (L0) | Core? |
|---|-------------------|---------------------------|:----:|
| T1 | "Is this laptop OK right now?" | `03-user-layer/alert-cards`, `01-ui-shell/status-bar` | ✔ |
| T2 | "Which program is talking to the most places on the internet? Is anything unusual?" | `09-visual-views/globe`, `services-tree` | ✔ |
| T3 | "One connection looks wrong. Find out why Symbiot flagged it." | `globe-panels`, `03-user-layer/details-view` | ✔ |
| T4 | "Stop it, without breaking anything else." | `04-action-confirm-ui/plan-view`, `confirm-dialogs` | ✔ |
| T5 | "How do you know Symbiot itself isn't sending your data somewhere?" | `status-bar` badge, `05-ai-ui/model-settings-ui` | ✔ |
| T6 | "Now check your server." | `02-connections-ui/project-switcher` | ✔ |
| T7 | "Undo what you did in task 4." | `04-action-confirm-ui/audit-viewer`, `10-module-detail-views/blocks-and-quarantine-vault` | |
| T8 | "What changed in system settings files this week?" | `10-module-detail-views/file-changes-view` | |

When they click a dead end: "What did you expect to happen there?" Write
the answer down. It's a free requirement (ch. 22).

**Variant for S4:** in T4, note whether they look for "block this
**program**" or "block this **address**". That answers whether per-app
blocking is a must.

### 3.4 Value conversation (10 min)

Ask each on a 0–10 scale, and write down the number **and** the reason:

1. "How useful would this be for your own machines?" (V1)
2. "How much better is this than what you do today?" (V2)
3. "How likely are you to recommend it to a developer friend?" (NPS; 0–6
   detractor, 7–8 passive, 9–10 promoter)
4. "Imagine it's finished and works as shown. What would you pay per month
   for your laptop + servers?" Ask **open** first. Then: "Would $5? $10?
   Would your team pay $49?" (H8, H9)
5. "What's the **one** thing that would make you uninstall it on day 1?"
6. "What feeling did you have when you saw the flagged connection?" (the
   emotion check, ch. 34)

### 3.5 Close (2 min)

"Can I show you the next version in about two weeks?"

## 4. Session C: buyer interview (team lead)

1. How many people and machines? Who handles security today?
2. **The last time a client, investor or auditor asked how you secure your
   machines: what did you answer? What did it cost you?**
3. What have you tried? (Wazuh, an EDR trial, cloud dashboards) Why did you
   stop?
4. How does your team buy tools? Card on file, a budget owner, a security
   review?
5. What would you need to see to pay $49–99 a month? (H9)
6. Must you see all machines in one place? Would a desktop App that
   connects to each machine directly work, or do you need a server?
   (H10, tests D-005)
7. What would make this a "no" from your clients or your security review?

## 5. After each session (15 min, same day)

- Fill in `templates/session-notes.md`: tasks, scores, quotes, surprises.
- Tag each finding: `pain` · `workaround` · `usability` · `value` ·
  `trust` · `price` · `feature-request`.
- **Feature requests aren't requirements** (ch. 32). Record the problem
  behind each one.
- Debrief with the note-taker: did we both see the same thing?

## 6. After each round of five

- Update the scores in `VALIDATION-PLAN.md` §5.
- Change the prototype, version it (L0 v0.2, v0.3…) and write down what
  changed and why in `DEMO-BUILD.md` §2.4.
- Rewrite `PERSONAS.md` if the stories don't match the persona.
