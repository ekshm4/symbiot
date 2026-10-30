# Product Spec: UI State Architecture (Entity-Handle)

**Section:** 01-frontend/01-ui-shell · **Spec:** ui-state-architecture
**Contracts:** app-feature-interface@1.0.0, config-schema@1.0.0
**Decisions:** Implements the intent of the existing `04-product-spec-canvas-entity-handle.md` for the new codebase.

## Summary
One Zustand store root where each view owns its own slice and exposes selectors; no view reads another's internal state.

## Problem
The prototype keeps all state in one flat object read by one render function — it won't scale to independent sections and AI-made targeted changes.

## Goals
- Slice per view
- Selectors as the only cross-view access
- Registration point
- Devtools in dev builds

## Non-goals
- Persisting view state across sessions (per view decision)
- Changing libraries

## Behavior
1. Each `SliceDef` from feature modules is mounted under its `name`; duplicate names fail at startup with the two feature ids.
2. Cross-slice reads are only possible through exported selectors (ESLint rule forbids importing another feature's slice internals).
3. Renaming a slice's internal field requires no change outside its feature folder (enforced by the lint rule and a type test).
4. Components subscribe with selectors so unrelated slice updates cause no re-render (verified by render counting test).
5. In development builds, Redux DevTools shows each slice separately.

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
- Components: none
- States to design: n/a
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
