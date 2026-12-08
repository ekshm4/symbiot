# Product Spec: Agent and App Wiring

**Section:** 99-integration · **Spec:** agent-app-wiring
**Contracts:** agent-internal-interfaces@1.0.0, app-feature-interface@1.0.0, tool-api@1.1.0, app-agent-protocol@1.0.0, event-schema@1.0.0, alert-schema@1.0.0, action-schema@1.0.0
**Decisions:** —

*Updated in the rebuild — see `00-foundation/CHANGES-rebuild.md`.*

## Summary
Assemble the real Agent from all its sections and the real App from all its feature modules, and confirm they speak the contracts to each other.

## Problem
Each section was built and tested in isolation against fakes; something has to put the real pieces together for the first time.

## Goals
- Fill both registries
- Real service composition
- Contract conformance across the real boundary
- Startup of the whole system

## Non-goals
- Changing any section's behavior
- Adding features not already specified

## Behavior
1. `crates/symbiotd/src/registry.rs` returns one instance of every Agent module (`03-agent/02`, `05`–`11`, including the rebuild's `compliance` and `cloud` modules) and the runtime composes the real EventSink, EventStore, ActionService, ToolRouter, AuditLog, ConfigService, StatusService, Store and LookupService; the Agent starts with all default-enabled modules healthy.
2. `app/src/shell/registry.ts` lists every App FeatureModule (`01-frontend/01`–`11`) and backend service (`02-backend/01`–`04`) and the shell mounts them; all default views appear.
3. A conformance test runs the real App against the real Agent and validates that every event, alert, plan and tool result crossing the socket matches its JSON Schema.
4. Every tool named in any section's `SECTION.md` exists in the real registry, and every App `calls` entry resolves to a real tool (no dangling references).
5. The whole system starts (Agent service + App) and reaches the 'protecting this machine, 0 alerts' state on a clean machine within 10 s.
6. A module or feature that fails to start is reported in the modules view and the CI log, and does not prevent the rest from running.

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
