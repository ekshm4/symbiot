# Definition of Ready

A section or spec may be handed to a build agent only when every box is
checked. The planning agent checks this; the build agent re-checks it on
pickup and returns anything that fails.

## Section (`SECTION.md`)
- [ ] Owned code paths are listed, and they do not overlap any other section
- [ ] Every contract used is listed with its exact version
- [ ] Every contract listed is at status Draft-frozen or later (not being edited)
- [ ] Mocks for standalone testing are listed and exist in `00-foundation/mocks/`
- [ ] Specs are listed in build order
- [ ] Tools exposed (or called) are listed
- [ ] Acceptance criteria are concrete and checkable
- [ ] "Do not touch" list is present
- [ ] No open questions
- [ ] No dependency on a **Proposed** decision (all relied-on decisions are Accepted)
- [ ] Agent sections: every tool listed is called by an App spec or marked palette-only in `COVERAGE.md` (D-051, Proposed)

## Increment (D-065, Proposed)
- [ ] The spec, or the behaviors being built, are pulled by the **active** increment in `20-increments/`
- [ ] Every behavior number the increment pulls exists in the spec, and it isn't pulled by any other increment or queue group (`tools/docs/check_docs.py`)
- [ ] Mocks and fixtures named in the increment's step 0 exist

## Spec (`product.md`)
- [ ] Goals and explicit Non-goals present
- [ ] Every Behavior item is a single falsifiable statement
- [ ] Empty, error and limit states are covered
- [ ] Plain-language strings written per `plain-language-guide.md`
- [ ] Technical layer described
- [ ] Every user action has a tool listed with effect, reversibility, actors
- [ ] Events/alerts produced are listed with categories from `event-schema.md`
- [ ] Config keys have types, defaults and limits
- [ ] Security/privacy notes present (redaction, permissions)
- [ ] No open questions

## Spec (`tech.md`)
- [ ] Mode stated (greenfield / change)
- [ ] Change mode: every reference is a verified `path:line @ commit`
- [ ] Greenfield mode: target files and public signatures listed
- [ ] Changes split into independently reviewable units
- [ ] Every Behavior item maps to at least one named test
- [ ] Rollout section present (even if "None")
- [ ] Nothing assumes context not written in the spec or its contracts
