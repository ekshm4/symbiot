# Product Spec: Tool Registry

**Section:** 03-agent/12-tool-api · **Spec:** tool-registry
**Contracts:** tool-schema@1.0.0, tool-api@1.1.0, operator-permissions@1.2.0
**Decisions:** —

## Summary
Publish the full, actor-filtered list of tools with their schemas, validate every call's arguments, and export descriptors for fixtures and for MCP.

## Problem
Humans, AI and the App must all see the same accurate catalogue; AI picks tools by reading it.

## Goals
- `tools.list` per actor/role
- Arg validation
- Descriptor export to `tools/fixtures/tools/`
- Core tool registration

## Non-goals
- Tool implementations

## Behavior
1. `tools.list` returns descriptors from `ToolRouter::list` filtered by the connection role, the declared actor and each tool's `actors`/`remote` fields.
2. Every `tools.call` validates `args` against the tool's JSON Schema (draft 2020-12) before dispatch; failures return `INVALID_ARGS` with the JSON pointer of the first error.
3. Every descriptor is validated against tool-schema at Agent start; an invalid descriptor disables that tool with an `agent/error` event.
4. `symbiotd --export-tools <dir>` writes one JSON file per tool (used to refresh `tools/fixtures/tools/`).
5. Tool list responses are stable-sorted by name.

## Plain-language layer
- None (no user-facing text).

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
