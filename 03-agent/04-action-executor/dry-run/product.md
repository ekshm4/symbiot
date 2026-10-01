# Product Spec: Dry Run

**Section:** 03-agent/04-action-executor · **Spec:** dry-run
**Contracts:** action-schema@1.0.0, operator-permissions@1.2.0, agent-internal-interfaces@1.0.0
**Decisions:** —

## Summary
Run a whole plan or a single tool in simulation: report exactly what would change, change nothing.

## Problem
Users and AI need to preview effects (e.g. privacy policy "DRY RUN" in the prototype) before trusting them.

## Goals
- Plan-level dry run
- Tool-level dry run
- Clear per-step would-change reports

## Non-goals
- Simulating tools that don't declare `dry_run: true` (they are reported as not previewable)

## Behavior
1. `actions.plan` with `dry_run: true` executes every step with `dry_run: true`, never waits for confirmation, and stores results in `step.dry_run_result`.
2. Steps whose tools don't support dry run are reported as `not_previewable` and skipped.
3. A dry run never produces side effects: verified by FakeToolRouter asserting no non-dry invocation occurred.
4. Dry-run plans are marked in events/audit with `dry_run: true`.

## Plain-language layer
- "Preview: this would <description>. Nothing was changed."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

## Config
No configuration keys.

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
