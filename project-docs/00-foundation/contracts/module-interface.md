# Contract: Module Interface

**Version:** 1.1.0 (1.1.0: added `ModuleContext.capture`, D-036) · **Status:** Draft-frozen
**Used by:** 03-agent/01 runtime (host), every Agent module (03-agent/02 capture sources, 03-agent/05–11)

Every Agent feature is a module. Modules are compiled into `symbiotd`
(no dynamic loading in v1) and registered in one place. A module never talks
to another module directly — only through events, tools, and the context the
runtime gives it.

## 1. Manifest

```rust
pub struct ModuleManifest {
    pub id: &'static str,            // snake_case, e.g. "file_watch"
    pub name: &'static str,          // "File Watch"
    pub version: &'static str,       // semver
    pub category: ModuleCategory,    // Capture | Detection | Assessment | Collection | Response | Traffic | Media | Ml | System
    pub description: &'static str,   // plain language, one sentence
    pub default_enabled: bool,
    pub needs: Needs,                // privileges / resources
    pub subscribes: &'static [EventFilter], // event categories/types it wants
    pub emits: &'static [EventKind],       // (category, type) pairs it produces
    pub config_schema: &'static str,       // JSON Schema for its config section
    pub tools: &'static [ToolDescriptor],  // see tool-schema.md
    pub builtin_rules: &'static [&'static str], // YAML rule files it ships
}

pub struct Needs {
    pub root: bool,
    pub ebpf: bool,
    pub network: bool,       // outbound network needed (e.g. feed updates) — must be opt-in
    pub paths_read: &'static [&'static str],
    pub paths_write: &'static [&'static str],
}
```

## 2. Trait

```rust
#[async_trait]
pub trait Module: Send + Sync {
    fn manifest(&self) -> &'static ModuleManifest;

    /// Validate config and prepare. No background work yet.
    async fn init(&mut self, ctx: ModuleContext, config: serde_json::Value) -> Result<(), ModuleError>;

    /// Start background work. Must return quickly; spawn tasks via ctx.spawn.
    async fn start(&mut self) -> Result<(), ModuleError>;

    /// Stop all work within 5 s. Must be safe to call twice.
    async fn stop(&mut self) -> Result<(), ModuleError>;

    /// Cheap, non-blocking status for health checks.
    fn health(&self) -> ModuleHealth;

    /// Called for each event matching `subscribes`. Must not block > 1 ms;
    /// offload heavy work to a task.
    async fn on_event(&self, event: &Event) -> Result<(), ModuleError> { Ok(()) }

    /// Execute one of this module's tools. The runtime has already checked
    /// permissions, gates and input schema before calling.
    async fn call_tool(&self, call: ToolCall) -> Result<ToolResult, ToolError>;

    /// Apply a new config at runtime without restart (return Err to require restart).
    async fn reconfigure(&mut self, config: serde_json::Value) -> Result<(), ModuleError>;
}
```

## 3. Context (what the runtime gives a module)

```rust
pub struct ModuleContext {
    pub emit: EventEmitter,        // emit(Event) -> redaction + queue; never blocks (drops counted)
    pub propose: ActionProposer,   // propose(PlanDraft) -> plan id (never executes)
    pub store: ModuleStore,        // scoped storage (storage-api.md), namespace = module id
    pub lookups: LookupReader,     // read IOC/allow lists
    pub clock: Clock,
    pub log: tracing::Span,
    pub spawn: TaskSpawner,        // tasks are cancelled on stop()
    pub agent: AgentInfo,          // agent id, hostname, version
    pub capture: Arc<dyn CaptureControl>, // file interests, probe info (agent-internal-interfaces)
}
```

## 4. Health

```rust
pub enum ModuleHealth {
    Starting,
    Ok { detail: Option<String> },
    Degraded { reason: String },   // e.g. "probe X failed to attach; falling back"
    Failed { reason: String },
    Stopped,
}
```

## 5. Rules

1. Modules are disabled at zero cost: a disabled module holds no probes,
   tasks or file handles.
2. A module failing `init` or `start` does not stop the Agent; it is marked
   `Failed` and reported via `system.modules` tool.
3. All tool side effects go through `call_tool`, which the runtime only calls
   after the action executor's gate. A module must not perform
   `write`/`destructive` effects from `on_event`.
4. Modules must emit events that validate against `event-schema.md`.
5. Every user-visible capability of a module has a tool (P4).
6. Modules may not read other modules' storage namespaces.
7. Module config lives under `[modules.<id>]` in `symbiotd.toml`.

## 6. Registration

One file lists modules (owned by 03-agent/01):

```rust
pub fn registry() -> Vec<Box<dyn Module>> { vec![ /* each section adds one line via its own PR */ ] }
```

Integration (99) is the only section that edits the registry to wire real
modules; sections test with `mock-module-host`.
