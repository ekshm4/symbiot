# 15-design

**Where the Claude Design files live, and how a new design version flows into
the specs and the build** (D-069, Proposed).

The visual design is made in **Claude Design**, in the Symbiot Desktop
project, which edits the same file in place (v2 now). This folder keeps a copy
of each version, a map from screens to specs, and a log, so that a new design
can be adopted in one pass instead of re-deciding everything.

| Path | What |
|------|------|
| `versions/symbiot-desktop-v1.html` | the first full prototype (all screens, top-tab layout) |
| `versions/symbiot-desktop-v2.html` | the professional refinement: sidebar, palette D (teal brand, pink = danger only) |
| `SCREEN-MAP.md` | every screen and panel → its specs → increment → status |
| `DESIGN-LOG.md` | each version: date, the prompt that made it, what changed, open fixes |

The HTML files are **references, not code**. They are prototypes (D-057). The
App is built from the specs with real components
(`00-foundation/design/component-library.md`), using the HTML for layout,
spacing and states.

## The loop: a new design version arrives

1. **Make the change in Claude Design**, in the existing project and file.
   Save the prompt you used in `prompts/design/` (the existing ones are
   listed in `prompts/README.md`).
2. **Export and save** the file as `versions/symbiot-desktop-vN.html`. Never
   overwrite an older version.
3. **Log it** in `DESIGN-LOG.md`: date, prompt file, what changed, what's
   still open.
4. **Run `prompts/design/design-to-specs.md`** (Claude Code or Cowork). It
   compares the new HTML with `SCREEN-MAP.md` and the specs and opens one
   PR. In that PR:
   - `SCREEN-MAP.md` gets updated
   - each screen that matches its specs is marked `matches`
   - each difference becomes a spec change for `prompts/planning/spec-refresh.md`,
     or a note that the design must change back
   - anything new that has no spec becomes a draft spec or a return-queue
     entry, never silent scope
   - colors, sizes and fonts that differ from
     `00-foundation/design/design-tokens.md` are listed as **Proposed token
     changes**
5. **Ek reviews the PR.** Accepted token changes update `design-tokens.md`
   (minor version bump). Accepted spec changes go through spec-refresh.
6. **Run `python3 tools/docs/check_docs.py`.** It checks that every spec path
   in `SCREEN-MAP.md` exists.
7. **Build.** Step 1 (frontend) of the active increment uses the newest
   version here as its visual reference. The build kickoff prompt names it.

## Rules

- One design file in Claude Design, edited in place (no duplicates or
  variants), plus versioned copies here.
- The design may move faster than the specs, but nothing reaches the build
  until the map and specs agree.
- Colors follow D-070: teal is the brand and the fix, pink is the alarm, amber
  is caution, blue is FYI.
