# 10-discovery

**Find out whether Symbiot is worth building, and what the smallest
version is, before building it.**

The specs in `01-frontend`, `02-backend` and `03-agent` describe *how* to
build Symbiot. This folder decides *whether to*, *for whom*, and *how
much*. It follows Marty Cagan's *Inspired*: assess the opportunity, pick a
persona, recruit charter users, prototype, test value, usability and
feasibility, and only then freeze the scope (D-061).

## Read in this order

| # | File | Answers |
|---|------|---------|
| 1 | `OPPORTUNITY-ASSESSMENT.md` | What problem, for whom, how big, why now, and is it go or no-go? |
| 2 | `PERSONAS.md` | Who v1 is for, and who it is **not** for (D-062) |
| 3 | `../00-foundation/principles.md` → "When principles conflict" | How we decide when principles pull apart (D-059) |
| 4 | `CHARTER-USERS.md` | The 6+ real users we build with, and the kill signal |
| 5 | `INTERVIEW-AND-TEST-GUIDE.md` | Scripts for problem interviews, prototype tests and buyer interviews |
| 6 | `DEMO-BUILD.md` | L0 prototype (discovery), L1 and L2 demos, the 60-second script (D-057) |
| 7 | [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md) | Can we build the risky parts? (S1–S12) |
| 8 | `VALIDATION-PLAN.md` | Hypotheses, pass marks, timeline and the decision gate |

`templates/` has the session notes template and the charter user letter.
`results/` holds the evidence, using anonymous IDs only.

## The 6–8 week loop

```mermaid
flowchart TB
  OA[Opportunity assessment] --> P[Personas]
  P --> R[Recruit charter users]
  R --> A[Problem interviews ×12]
  A --> L0[L0 prototype v0.1]
  L0 --> T[Test round: 5 users]
  T --> C{Pass marks met?}
  C -- not yet --> L0
  S[Feasibility spikes S1–S12] --> G
  C -- yes --> G{Decision gate}
  G -- pass --> W2[Freeze MVP scope → Wave 2 docs → build L1]
  G -- fail --> PV[Pivot options in the assessment §10]
```

## What's waiting on Ek

Search this folder for **NEEDS EK**. Ops Agent task T4 lists these markers
every Monday. The ones that block the start:

1. weekly hours
2. market focus
3. the license model
4. the charter thank-you offer
5. agreeing to the pass marks in `VALIDATION-PLAN.md`
