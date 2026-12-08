# Product Spec: Plain Summaries

**Section:** 01-frontend/03-user-layer · **Spec:** plain-summaries
**Contracts:** app-feature-interface@1.0.0, alert-schema@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
Render alert and event text for humans consistently: names instead of numbers, friendly program names, relative times, and the three-question structure everywhere.

## Problem
Rules produce templates; the UI must make them read well and fill gaps without jargon.

## Goals
- Friendly names for processes, apps, places
- Relative times
- Fallback wording when fields are missing
- Consistent formatting helpers

## Non-goals
- LLM-generated summaries (Explain is separate and optional)

## Behavior
1. Process names are shown with a friendly app name when known from desktop entries (e.g. `chrome` → "Chrome") and the raw name in Pro view.
2. IPs are shown as "a server in <city>, <country>" when geo exists, else "an unknown server"; the IP is in the technical line.
3. Times show relative ("2 min ago") with exact time on hover/Pro.
4. Any `unknown` placeholder from templates is rendered as "an unknown <thing>" grammatically.
5. Helpers are pure functions with unit tests covering every alert category.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- `formatPlain` helpers exported for other sections (via user-layer FeatureModule utilities)

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: none
- States to design: n/a
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
