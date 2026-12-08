# Validation Plan

**Status:** Draft v0 · 2026-10-01 · this is the gate for the scope freeze
(D-061).

Before building, we need evidence that Symbiot is **valuable** (people
want it), **usable** (people can work it) and **feasible** (we can build
it). Those are Cagan's three checks (*Inspired*, ch. 21). The newer
edition adds a fourth, **viable**: it works as a business. We test all
four.

Each hypothesis below has a test, a pass mark and a date. The pass marks
are proposals: **NEEDS EK** to accept or change them before testing
starts. Never move a pass mark after seeing the result.

## 1. Hypotheses

| ID | Risk | Hypothesis | Test | Pass mark |
|----|------|------------|------|-----------|
| **H1** | value | Developers who run servers have had a concrete "is something wrong?" moment in the last 12 months | Session A, Q2 | ≥ 7 of 12 tell a specific recent story |
| **H2** | value | A plain one-sentence explanation plus evidence is worth more to them than raw data | Session B, V1/V2 + T3 behavior | V1 average ≥ 7/10 by round 3 |
| **H3** | value | Watching what AI coding agents do on the machine is a real pain | Session A, Q6 | ≥ 4 of 12 raise it as a worry before we mention it as a feature |
| **H4** | usability | The persona can do the core tasks (T1–T6) without help | Session B tasks | ≥ 80% ✔ on each core task by round 3; no task with > 1 ✖ in the final round |
| **H5** | value / trust | They would install a root background service from a new solo developer **if** the trust docs answer their questions | Session A, Q4 + the trust docs shown in round 2 | ≥ 8 of 12 say yes, or yes with conditions we can meet |
| **H6** | value | Local-first is a **reason to choose**, not just a nice extra | Session A, Q5 | ≥ 6 of 12 bring up local or private as a deciding factor |
| **H7** | value | The per-program network view (Globe) is the "aha" moment | Session B, first impression + emotion question | ≥ 5 of 10 name it as the most useful thing, unprompted |
| **H8** | viability | Some individuals pay a small amount | Session B, Q4 + the honest pricing page (§3) | ≥ 30% name ≥ $5/month unprompted; pricing-page "notify me" ≥ 5% of visitors |
| **H9** | viability | Team leads pay $49–99/month | Session C, Q5 | ≥ 3 of 6 leads say yes, naming the budget owner |
| **H10** | viability | Teams accept a direct App ↔ Agents model, with no server | Session C, Q6 | ≥ 4 of 6 accept it; if not, D-005 needs a team-level rethink |
| **H11** | viability | Charter users can be recruited | `CHARTER-USERS.md` | ≥ 8 pass the screener within 3 weeks (the kill signal is < 5) |
| **H12** | value | The message makes targeted visitors sign up | waitlist page | ≥ 10% of targeted visitors join (§3) |
| **F1–F12** | feasibility | the spikes S1–S12 | [archived feasibility report](https://github.com/ekshm4/symbiot-docs/blob/4efa9beb8a913869a376f48800f1273af104643d/10-discovery/FEASIBILITY-SPIKES.md) | S1, S2, S3 and S10 pass. S5 and S6 pass or have a written fix. |

## 2. Timeline (6–8 weeks; NEEDS EK: start date and hours per week)

| Week | Value / usability | Feasibility | Viability |
|------|-------------------|-------------|-----------|
| 1 | Recruit (H11); first problem interviews | S1 | First buyer interviews |
| 2 | Problem interviews → 12 total (H1, H3, H5, H6); L0 v0.1 built (`DEMO-BUILD.md`) | S2, S3 | |
| 3 | **Round 1** prototype tests (5 people) | S4 | waitlist page live (H12) |
| 4 | Change the prototype → v0.2; **Round 2** (trust docs shown) | S5 | honest pricing page (H8) |
| 5 | v0.3; **Round 3** | S6, S10 | 6 buyer interviews done (H9, H10) |
| 6 | Optional **Round 4** if H4 isn't met | S7–S9 | |
| 7–8 | Decision gate (§4) | S11, S12 or deferred | |

## 3. Demand tests: honest only

- **Waitlist page:**
  - It states what Symbiot is, what's ready (nothing yet, just a
    prototype) and what joining means.
  - There's one optional box: "I'd talk to the founder for 30 minutes".
  - It counts visitors **from targeted posts and interviews only**, so the
    rate means something.
- **Pricing page ("fake door"):**
  - It shows the draft plans and says plainly that **pricing isn't final
    and nothing can be bought yet**.
  - The button is "Notify me when this plan is ready". It never looks like
    a checkout.
  - This keeps the trust promise: a security tool doesn't start by
    tricking people.
- **No analytics that track people across sites.** The page counts
  visits and sign-ups with a privacy-respecting, cookie-free counter, or
  server logs (P1 in spirit, even for the website).
  **NEEDS EK:** hosting choice.

## 4. The decision gate (end of week 7–8)

| Result | Meaning | Next step |
|--------|---------|-----------|
| **Pass:** H1, H2, H4, H5, H11 and F1–F3 + F10 pass; H8 or H9 pass | Valuable, usable, buildable, and someone will pay | Freeze `MVP-SCOPE.md` (D-061) → write Wave 2 → build L1 |
| **Mixed:** value passes, usability doesn't (H4) | Right problem, wrong design | One more prototype round (2 weeks), then re-gate |
| **Mixed:** value and usability pass, viability doesn't (H8 and H9 fail) | People want it but won't pay | Rethink the business model before building: an open-source core with paid team features, sponsorship, or services. Viability needs its own round of interviews. |
| **Fail:** H1 or H11 fails | The problem isn't painful enough for this persona | Pivot options in `OPPORTUNITY-ASSESSMENT.md` §10 |
| **Feasibility fail** (F1 or F3) | The core can't be built as specced | Change D-015 or the capture design before anything else |

Write the outcome as a new decision (D-0xx, "Validation gate result") with
the evidence linked.

## 5. Results log

Fill this in after every round. Never edit past rows; add new ones.

| Date | Round | n | T1 | T2 | T3 | T4 | T5 | T6 | V1 avg | V2 avg | NPS | WTP ≥ $5 | Notes |
|------|-------|---|----|----|----|----|----|----|--------|--------|-----|----------|-------|
| | A (problem) | | — | — | — | — | — | — | — | — | — | — | H1: _/12 · H3: _/12 · H5: _/12 · H6: _/12 |
| | B1 | 5 | _✔/_~/_✖ | | | | | | | | | | |
| | B2 | 5 | | | | | | | | | | | |
| | B3 | 5 | | | | | | | | | | | |
| | C (buyers) | | — | — | — | — | — | — | — | — | — | — | H9: _/6 · H10: _/6 |

Raw notes: `10-discovery/results/` (anonymous IDs only).
