# Mock: `mock-module-host` (test harness for one Agent module)

**Purpose:** build and test a single module (e.g. File Watch) without the
full runtime, pipeline or other modules.
**Location:** `crates/symbiot-module-testkit/`

## Provides

1. A `ModuleContext` implementation with:
   - `emit` that records events in memory and validates against event-schema
   - `propose` that records plan drafts
   - in-memory `ModuleStore`
   - controllable `Clock`
   - fixture-backed `LookupReader`
2. Helpers:
   - `host.init(module, config_json)` / `start` / `stop`
   - `host.feed(event)` — deliver a subscribed event to `on_event`
   - `host.call(tool, args, actor, dry_run)` — call a tool as if gated & confirmed
   - `host.emitted()` / `host.proposed()` — assertions
   - `host.assert_manifest_valid()` — manifest, config schema and tool descriptors valid
3. Capture fakes (for modules that normally need eBPF): a trait-backed
   source the module can be constructed with, fed from fixture files.

## Rule

Every Agent module's section acceptance includes a test suite running
entirely on `mock-module-host`, no root required.

## Trait fakes (agent-internal-interfaces)

`symbiot-testkit` also provides in-memory fakes for every trait in
`contracts/agent-internal-interfaces.md` (`FakeEventSink`, `FakeEventStore`,
`FakeAlertStore`, `FakeRedactor`, `FakeToolRouter`, `FakeActionService`,
`FakeAuditLog`, `FakeConfigService`, `FakeStatusService`, `FakeStore`,
`FakeLookupService`, `FakeCaptureControl`). Non-module Agent sections (capture, pipeline,
executor, tool API, CLI) test against these.
