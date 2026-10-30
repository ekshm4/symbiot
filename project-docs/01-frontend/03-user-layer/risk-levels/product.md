# Product Spec: Risk Levels

**Section:** 01-frontend/03-user-layer · **Spec:** risk-levels
**Contracts:** app-feature-interface@1.0.0, alert-schema@1.0.0, event-schema@1.0.0, tool-api@1.1.0
**Decisions:** —

## Summary
Show FYI / WATCH / ACT NOW consistently with color, text and counts, and summarize the machine's overall state in one line.

## Problem
Users need an instant read of 'am I OK?' without interpreting severities 1–5.

## Goals
- RiskBadge usage everywhere
- Overall status line
- Counts per level

## Non-goals
- Custom risk scales

## Behavior
1. Severity maps to labels exactly as alert-schema: 1→FYI, 2–3→WATCH, 4–5→ACT NOW.
2. The overall line reads: "All clear" (no open WATCH/ACT NOW), "<n> things to watch", or "<n> need you now".
3. Color is never the only signal: each badge has its text label.
4. Counts update live.

## Plain-language layer
- None.

## Technical layer (Pro view)
Raw fields and identifiers are shown in the details view per `design/component-library.md`.

## Agent tools called
None — this spec does not call the Agent directly.

## Services used
None.

## Provides to other sections
- Nothing beyond its own views.

## Palette commands
None.

## Settings
No settings.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows P3, P5, P6: no secret values in the webview; AI output is never executed directly; captured content is shown as data.

## Design references
- Components: `RiskBadge`
- States to design: all clear, watch, act now
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
