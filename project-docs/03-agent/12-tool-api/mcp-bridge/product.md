# Product Spec: MCP Bridge (opt-in)

**Section:** 03-agent/12-tool-api · **Spec:** mcp-bridge
**Contracts:** tool-api@1.1.0, app-agent-protocol@1.0.0, agent-internal-interfaces@1.0.0, operator-permissions@1.2.0
**Decisions:** D-022 (Proposed)

## Summary
Let external AI clients (any MCP-capable assistant) use Symbiot's tools through the Model Context Protocol, under exactly the same permissions as the built-in Operator.

## Problem
Headless servers and users with their own AI tools need access without Symbiot embedding an LLM in the Agent (D-022).

## Goals
- `symbiot mcp serve` over stdio
- Tools mapped from the registry
- Actor = operator (or copilot when read-only mode)
- Opt-in and off by default

## Non-goals
- MCP resources/prompts beyond tools and a status resource
- Remote MCP over HTTP in v1

## Behavior
1. `symbiot mcp serve` refuses to start unless `mcp.enabled = true` in symbiotd.toml, printing how to enable it.
2. When running, it connects to the local socket and exposes every tool visible to actor `operator` (or `copilot` with `--read-only`) as MCP tools with the same names (dots replaced by `__`), descriptions and input schemas.
3. Write/destructive MCP tool calls create a plan via `actions.plan` and return the plan id with the message that a human must confirm it in the App or CLI; they never execute directly.
4. Captured content in tool results is wrapped as data with a notice that it is untrusted.
5. All MCP activity is audited with actor `operator` and client name `mcp:<client>`.

## Plain-language layer
- "External AI connected through MCP: <client>. It can see and propose, but you confirm every change."

## Technical layer
Full event/alert fields as defined in the contracts; shown in the App details view.

## Tools
None — this spec exposes no tools.

## Events and alerts produced
None.

## Config
Under `[mcp]` in `symbiotd.toml` unless the key shows a full path.

| Key | Type | Default | Limits |
|---|---|---|---|
| `mcp.enabled` | bool | `false` | — |

## Performance budget
Inherits the section budget in `SECTION.md`.

## Security and privacy notes
Follows principles P2, P5, P6. No secret values are stored or emitted.

## Design references
None — backend spec. User-facing strings above are rendered by App sections.

## Open questions
None.
