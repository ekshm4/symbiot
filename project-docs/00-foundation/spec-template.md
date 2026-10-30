# Spec Template

Every spec is a folder with exactly two files: `product.md` and `tech.md`.
Every section has one `SECTION.md`. A build agent must be able to implement
a spec from these files plus the contracts they name — nothing else.

Adapted from the Warp-style `product.md` + `tech.md` pair, extended for
Symbiot's independent-section, agentic model.

---

## `SECTION.md` template

```markdown
# Section: <agent|app>/<nn>-<name>

## Purpose
2–3 sentences in plain language.

## Owns
- Code folder(s) this section may create and edit: `<path>`
- Nothing outside these paths may be edited.

## Contracts used
| Contract | Version |
|----------|---------|

## Mocks used for standalone testing
- `00-foundation/mocks/<mock>.md`

## Specs in this section (build order)
1. `<spec-slug>/` — one line
2. ...

## Tools exposed (Agent sections) / Tools called (App sections)
| Tool name | Effect | Notes |
|-----------|--------|-------|

## Section acceptance criteria
- [ ] every spec's tests pass
- [ ] runs standalone against the listed mocks
- [ ] every user-visible action has a matching tool (P4)
- [ ] performance budget met (Agent sections)
- [ ] <section-specific checks>

## Do not touch
- <paths, contracts, behaviors explicitly off-limits>

## Open questions
- none | <list — section is not ready while any remain>
```

---

## `product.md` template

```markdown
# Product Spec: <feature name>

**Section:** <agent|app>/<nn>-<name> · **Spec:** <slug>
**Contracts:** <contract@version, ...>
**Decisions:** <D-xxx, ...>

## Summary
1–3 sentences: what, for whom, in plain language.

## Problem
What is missing or risky without this.

## Goals
- Independently testable bullets.

## Non-goals
- What this spec explicitly does NOT do.

## Behavior
Numbered. Each item is ONE falsifiable statement. Cover happy path, empty
state, error states, limits, and accessibility where relevant.
1. ...

## Plain-language layer
The exact user-facing strings (alert text, buttons, confirms, errors,
empty states), following `plain-language-guide.md`.

## Technical layer
What the Pro/details view shows.

## Tools
| Tool | Effect (read/write/destructive) | Reversible | Actors allowed |
|------|--------------------------------|-----------|----------------|

## Events and alerts produced
| event.category / event.type | When |
|-----------------------------|------|

## Config
| Key | Type | Default | Limits |
|-----|------|---------|--------|

## Performance budget
CPU / memory / latency limits, or "inherits section budget".

## Security and privacy notes
Redaction, permissions, data that must never be stored or sent.

## Design references
Design tokens/components used, or "none — implementer proposes and flags".

## Open questions
None | list (spec not ready while any remain).
```

---

## `tech.md` template

`tech.md` has two modes (D-035).

```markdown
# Tech Spec: <feature name>

**Product spec:** [product.md](product.md)
**Mode:** greenfield | change
**Code researched at:** <commit hash> | n/a (greenfield)

## Context
Which layers this crosses and why this is the right layer.

## Relevant current code          (change mode only)
- `path/to/file.rs:42-58 @ <hash>` — what it does today (verified, not guessed)

## Target layout                  (greenfield mode)
- `path/to/new_file.rs` — responsibility
- public types/functions and their signatures

## Proposed changes
### 1. <unit — reviewable on its own>
What, where, why.
### 2. ...

## Data and contracts
Exact structs/types mapped to the contracts they implement.

## Testing
Named tests per Behavior item:
| Behavior # | Test name | Type (unit/integration/e2e/manual) |
|-----------|-----------|-------------------------------------|

## Rollout / migration
"None" is a valid answer; the section must be present.
```

---

## Rules

1. One spec per PR-sized change. More than ~10 Behavior items → split.
2. Non-goals are mandatory.
3. Change-mode `tech.md` pins a commit and uses only verified references.
4. Greenfield `tech.md` never invents existing code; it defines new code.
5. If a build agent needs a file or contract not listed, the spec is
   incomplete — stop and return it.
6. Every Behavior item gets at least one named test.
