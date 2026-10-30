# Changes to 00-shared made during Batch 2

| File | Change | Version |
|------|--------|---------|
| `contracts/agent-internal-interfaces.md` | **New.** Rust traits Agent sections meet through (EventSink, EventStore, AlertStore, Redactor, ToolRouter, ActionService, AuditLog, ConfigService, StatusService, LookupService, CaptureControl) | 1.0.0 |
| `contracts/module-interface.md` | Added `ModuleContext.capture` (CaptureControl) | 1.0.0 → 1.1.0 |
| `contracts/operator-permissions.md` | Added §6 suggestion tools (Copilot may call `ml.suggest_labels`) | 1.0.0 → 1.1.0 |
| `mocks/mock-module-host.md` | Testkit provides fakes for every internal trait | — |
| `decisions-log.md` | Added D-036 (Accepted), D-037–D-040 (Proposed) | — |
| `README.md` | Contracts index updated | — |

All changes are additive (minor versions); nothing in Batch 1 was broken.
