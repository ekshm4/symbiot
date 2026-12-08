# Product Spec: Design System Components

**Section:** 01-frontend/01-ui-shell · **Spec:** design-system-components
**Contracts:** app-feature-interface@1.0.0, config-schema@1.0.0
**Decisions:** —

## Summary
Build the shared component library from `design/component-library.md` with the prototype's look, both themes, accessibility and Storybook stories.

## Problem
Independent sections must look like one product; that only works with one component set.

## Goals
- All listed components
- Tokens only (no raw colors)
- Dark + light
- Keyboard + screen-reader support
- Stories for each

## Non-goals
- Feature-specific composites (owned by feature sections)

## Behavior
1. Every component in component-library.md exists under `app/src/ui/` with typed props matching the table.
2. No component uses a color, size or font not from design tokens (lint rule forbids hex/rgb literals in `app/src/ui`).
3. Every interactive component is reachable by Tab and shows a 2 px `--hot` focus ring.
4. Every icon-only control requires an accessible label (TypeScript-enforced prop).
5. Each component has Storybook stories for dark and light, and a visual test per story.
6. Animations stop when `ui.motion` is false or OS reduce-motion is on.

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
- Components: `(all)`
- States to design: default, hover, focus, disabled, loading, error
- Tokens: `00-foundation/design/design-tokens.md`; prototype look is the reference.

## Open questions
None.
