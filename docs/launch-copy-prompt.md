# Launch-copy prompt

A reusable prompt for writing launch copy for a product from its own codebase,
rather than from its name. Two things make it work: the deepest-logic sweep in
step 1.4, where the real differentiator usually hides because the person who
built it thought it was plumbing, and the three-way BUILT / IN PROGRESS /
PLACEHOLDER split, which is what stops an agent confidently advertising a stub.

For Symbiot specifically: **positioning language comes from `project-docs/`**
(vision, principles, the plain-language guide, `80-go-to-market/trust/`), and
**capability claims come from the code in this repository** (`app/`, `agent/`). Taking both
from code misses the product's own words; taking both from the docs
advertises a design.

The output of one run of this prompt is `docs/launch-copy.md`.

---

```
You are writing LinkedIn launch copy for a software product, working from
its codebase. Do not write a single line of copy until you have read the
repo. Marketing invented from a product name is the failure mode here.

STEP 1 — READ THE REPO, IN THIS ORDER
1. README, plus any walkthrough / PLAN / PROGRESS / docs files.
2. The landing or marketing page source, if one exists (often a
   content.ts / copy.json / sections folder), or a positioning/vision
   document. This is the product's OWN positioning language. Prefer it
   over anything you invent — if the team already has a phrase for what
   they built, use their phrase.
3. The route/feature list and the API router list. This is the honest
   inventory of what exists.
4. The deepest-logic directories — ingest, parsers, agent tools,
   connectors, billing, anything money- or data-critical. Read the module
   docstrings and top-of-file comments. The strongest differentiator is
   usually buried here and absent from the README, because the person who
   built it thought it was plumbing.
5. Auth, tenancy, permissions, secrets handling. This is where the trust
   claims come from.

STEP 2 — CLASSIFY EVERY FEATURE BEFORE YOU WRITE
Build three lists:
  BUILT       — shipped and working
  IN PROGRESS — partially built
  PLACEHOLDER — a "coming soon" stub, a TODO, an empty component
Only the BUILT list may appear as a capability. Never describe a
placeholder as a feature; a prospect will click it. Say explicitly at the
end which items you excluded and why.

STEP 3 — FIND THE REAL HOOK
Rank the BUILT features by how hard they'd be for a competitor to copy
and how specific the pain is. The winner is usually NOT the feature in
the README headline. Favor:
  - the thing that removes a humiliating manual ritual
  - the thing that makes output acceptable to an outside authority
    (an auditor, a lender, a regulator, a customer's procurement team)
  - the constraint the team honored that a lazier team wouldn't have
Lead the post with that, not with the tech stack. Nobody has ever been
moved by a framework list.

STEP 4 — VERIFY EVERY CLAIM, AND REPORT WHAT'S WRONG
For each claim in your draft, name the file that proves it. If the
product's own existing marketing copy overstates something the code
doesn't do, flag it separately as something to fix before posting — those
are the lines a security-minded reader will test them on. Where a
limitation exists, either frame it honestly as a benefit (if it truly is
one) or leave it out — never hide it behind vague wording.

STEP 5 — WRITE
Ask me, or infer from the repo and state your assumption, on these two
before writing:
  a) Is this a LAUNCH ("here it is, use it") or a TEASER ("here's what's
     coming")? A teaser gets no dates, no signup CTA, no "available now".
  b) Is this COMPANY voice ("we're building") or EMPLOYEE voice ("I've
     been building")? Employee voice makes no roadmap commitments and no
     security guarantees — those aren't an individual's to make. If it's
     the product's first ever public mention, say so and note that
     timing is the brand owner's call, not the poster's.

Deliver exactly this:
  1. A long-form post (the flagship).
  2. A short variant, under 1,300 characters.
  3. Hashtags for each — 5-8 for company voice, 3-5 for personal voice.
  4. A short notes section: claims you softened, features you excluded,
     and existing marketing copy that needs correcting.

LINKEDIN FORMAT RULES
  - Plain text. Markdown bold does not render on LinkedIn. Use CAPS for
    section labels and ">" for bullets.
  - Short lines, hard-wrapped around 68 characters, blank line between
    every block. Dense paragraphs don't get read on a phone.
  - The whole post must fit LinkedIn's 3,000-character limit, hashtags
    included. Measure it; don't estimate.
  - The first three lines carry the whole post — everything after is
    behind the "see more" fold. Put the hook there, never the context.
  - Specific numbers and named scenarios over adjectives. "14 days
    overdue" beats "powerful automation".
  - No "excited to announce", no "game-changing", no "revolutionize".

The product is: [APP NAME]. The repo is at: [PATH].
```
