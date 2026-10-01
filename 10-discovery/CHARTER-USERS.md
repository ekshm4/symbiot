# Charter Users

**Status:** Draft v0 · 2026-10-01 · owner: Ek

Charter users are a small group of real target users who help shape
Symbiot from the start. They test prototypes, answer questions and run
early builds. If they're happy at launch, they say so publicly. The method
is Cagan's charter user program (*Inspired*, ch. 15). This file is
Symbiot's version.

**The goal is to launch with at least 6 happy, live, referenceable
users**: people who use Symbiot on their real machines and agree to be
named or quoted. A launch with no references is a red flag to every
careful buyer, and a security tool gets more careful buyers than most.

## 1. Who we recruit

| Group | How many to recruit | Target at launch | Persona |
|-------|-----------------:|----------------:|---------|
| Individual developers who run a server | 10–15 | 6 references | Amani (`PERSONAS.md`) |
| Team leads (3–20 engineers) | 4–6 | 2–3 references | Lena |

Individual users behave like consumers, so we recruit more of them than
Cagan's 8–10 for business customers. Never take more than about 15
individuals and 6 teams. Above that we can't work closely enough with
each one.

## 2. The deal (plain language, also in `templates/charter-agreement.md`)

**What they get:**

- a real say in what Symbiot becomes
- early builds before anyone else
- direct contact with the founder
- free use through launch, and a lasting thank-you price (**NEEDS EK:**
  for example, the first year of Pro free)

**What we ask:**

- a 30-minute interview now
- 3–4 prototype sessions of 45 minutes over about 6 weeks
- installing early builds on a real (non-critical) machine when they're
  ready
- quick written feedback
- if they're happy at launch, a public quote or reference

**What we never do:**

- take money up front
- build a custom version for one person or team (D-060)
- collect data from their machines (P1)
- quote them without asking first

## 3. Screening: find the angry ones, not the fans

Cagan's chapter 35 interview with Jeff Bonforte splits early users into
**Lovers** and **Irrationals**:

- **Lovers** love the technology. They mislead feature choices.
- **Irrationals** are angry about the problem itself. They show its real
  value.

We want Irrationals. Screening questions, to ask by message or a 5-minute
call:

1. Which Linux machines do you look after? (we need at least 1 besides the
   laptop)
2. **When was the last time you worried something was wrong on one of
   them? What happened?** (we need a real story from the last 12 months)
3. What did you do about it? How long did it take?
4. What do you use today to keep an eye on your machines?
5. What do you do for work? (security specialists → note it, but not as
   the core group)

| Signal | Accept | Hold |
|--------|--------|------|
| A specific, recent story with emotion ("I was furious / scared / lost a weekend") | ✔ | |
| Talks mostly about eBPF, Rust or the terminal, with no story | | ✔ (a Lover: welcome as a tester, not counted for validation) |
| Only a laptop, no other machines | | ✔ (outside the persona) |
| A team lead with a recent client or audit question | ✔ for the team group | |

Keep a mix:

- at least 3 people outside Ek's own network
- at least 2 women (security tools are tested on narrow groups far too
  often)
- at least 2 on a Raspberry Pi or homelab
- both global and East African users (**NEEDS EK:** market focus,
  `OPPORTUNITY-ASSESSMENT.md` Q2)

## 4. Where to find them

Order them by how close each source is to the persona. Never spam; follow
each community's rules:

1. People Ek already knows who match the screener: classmates, developer
   friends, colleagues who run servers. Cap these at 40% of the group.
2. Local developer communities and meetups in Kigali and the region
   (**NEEDS EK:** names).
3. Linux, self-hosting and homelab communities. **Rule:** read the
   community's self-promotion rules first, and ask the moderators when in
   doubt. Post a *request for interviews*, not an ad.
4. People who sign up on the waitlist page and tick "I'd talk to the
   founder for 30 minutes".
5. Team leads: founders and CTOs in startup communities and accelerator
   networks, and through individual users ("who looks after security on
   your team?").

## 5. Cadence

| Week | With charter users |
|------|---------------------|
| 1–3 | Screen and interview (problem interview, `INTERVIEW-AND-TEST-GUIDE.md` §2) |
| 3–7 | 3–4 rounds of L0 prototype tests (§3 of the guide), 5 people per round |
| 8 | Results shared back with them: "here's what we changed because of you" |
| After the freeze | Early builds on their real machines (L1/L2); weekly 10-minute check-ins |
| Launch − 2 weeks | Confirm who is live, happy and willing to be named. **No reference is launch-ready until they've used a real build for at least 2 weeks.** |

## 6. Tracking

Keep this table in a private sheet, **not in the repo**: it holds names
and contact details. The repo only keeps anonymous IDs (C01, C02…).

| ID | Group | Recruited from | Screener story (1 line) | Status | Sessions done | Reference? |
|----|-------|----------------|---------------------------|--------|---------------|------------|
| C01 | individual | | | invited / active / dropped | 0 | no / maybe / yes |

**Personal data:** names, emails and recordings are personal data under
Rwanda's Law No. 058/2021 on personal data and privacy, and under GDPR
for anyone in the EU. Ask for consent before recording. Store
recordings privately and delete them 90 days after the notes are written,
unless the person agrees to longer. The Ops Agent only sees anonymous IDs
(D-058).

## 7. The kill signal

If **fewer than 5 people** pass the screener after **3 weeks** of active
recruiting, the problem probably isn't painful enough for this persona
(Cagan, ch. 15). Stop and revisit `OPPORTUNITY-ASSESSMENT.md`: a
different persona, a narrower problem (H3, the AI-agent watcher), or a
team-first product. Write the result in `VALIDATION-PLAN.md` §5.
