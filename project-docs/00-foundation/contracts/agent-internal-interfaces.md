# Contract: Agent Internal Interfaces

**Version:** 1.0.0 · **Status:** Draft-frozen · Added in Batch 2 (D-036)
**Used by:** every Agent section

Agent sections never call each other's code directly. Inside `symbiotd` they
meet only through these Rust traits, defined in the shared crate
`crates/symbiot-contracts` (built with the mocks, before sections start).
Each trait has one **implementing** section and in-memory **fakes** in
`crates/symbiot-testkit` for standalone testing. Integration (99) wires the
real implementations together.

| Trait | Implemented by | Consumed by |
|-------|----------------|-------------|
| `EventSink` | 03-agent/03 event-pipeline | 03-agent/02 capture, all modules (via `ModuleContext.emit`) |
| `EventStore` | 03-agent/03 | 03-agent/12 tool API, 03-agent/11 ML, modules (read) |
| `AlertStore` | 03-agent/03 | 03-agent/12, 03-agent/11 |
| `Redactor` | 03-agent/02 capture-core (redaction spec) | 03-agent/02, 03-agent/03, 03-agent/04, 03-agent/09 |
| `ToolRouter` | 03-agent/01 runtime (module-loader) | 03-agent/04 executor, 03-agent/12 |
| `ActionService` | 03-agent/04 action-executor | 03-agent/12, modules (via `ModuleContext.propose`) |
| `AuditLog` | 03-agent/04 | everyone that records |
| `ConfigService` | 03-agent/01 runtime | 03-agent/12, modules |
| `StatusService` | 03-agent/01 runtime | 03-agent/12 |
| `Store` (storage-api) | 03-agent/01 runtime | 03-agent/03, 03-agent/04, 03-agent/11, modules |
| `LookupService` | 03-agent/03 enrichment | modules (read), 03-agent/12 (`lookups.*`) |
| `CaptureControl` | 03-agent/02 capture-core | modules (via `ModuleContext.capture`), 03-agent/01 self-protection |

## Signatures

```rust
pub trait EventSink: Send + Sync {
    /// Never blocks. Returns Dropped if the queue shed the event.
    fn emit(&self, event: Event) -> EmitOutcome;          // Accepted | Dropped
}

#[async_trait] pub trait EventStore: Send + Sync {
    async fn query(&self, q: EventQuery) -> Result<Page<Event>, StoreError>;
    async fn get(&self, id: &EventId) -> Result<Option<Event>, StoreError>;
    fn subscribe(&self, filter: Condition) -> Subscription<Event>;   // bounded; drop-oldest
    async fn set_training_label(&self, id: &EventId, label: TrainingLabel, by: Actor) -> Result<(), StoreError>;
}

#[async_trait] pub trait AlertStore: Send + Sync {
    async fn query(&self, q: AlertQuery) -> Result<Page<Alert>, StoreError>;
    async fn get(&self, id: &AlertId) -> Result<Option<Alert>, StoreError>;
    async fn set_status(&self, id: &AlertId, status: AlertStatus, by: Actor, note: Option<String>) -> Result<Alert, StoreError>;
    fn subscribe(&self, filter: Condition) -> Subscription<Alert>;
}

pub trait Redactor: Send + Sync {
    fn redact_event(&self, event: &mut Event);                              // fills symbiot.redactions
    fn redact_text(&self, text: &str) -> (String, Vec<Redaction>);
    fn redact_json(&self, value: &mut serde_json::Value, path_hint: &str) -> Vec<Redaction>;
}

#[async_trait] pub trait ToolRouter: Send + Sync {
    fn list(&self, actor: &Actor, role: Role) -> Vec<ToolDescriptor>;
    fn describe(&self, name: &str) -> Option<ToolDescriptor>;
    /// Invokes the owning module. Caller (executor or read path) has already gated.
    async fn invoke(&self, call: ToolCall) -> Result<ToolResult, ToolError>;
}

#[async_trait] pub trait ActionService: Send + Sync {
    async fn plan(&self, draft: PlanDraft, actor: Actor) -> Result<Plan, ToolError>;
    async fn confirm(&self, plan: &PlanId, step: StepSelector, by: Actor, channel: Channel) -> Result<Plan, ToolError>;
    async fn cancel(&self, plan: &PlanId, by: Actor) -> Result<Plan, ToolError>;
    async fn pause(&self, plan: &PlanId, by: Actor) -> Result<Plan, ToolError>;
    async fn resume(&self, plan: &PlanId, by: Actor) -> Result<Plan, ToolError>;
    async fn retry_step(&self, plan: &PlanId, step: &StepId, by: Actor) -> Result<Plan, ToolError>;
    async fn skip_step(&self, plan: &PlanId, step: &StepId, by: Actor) -> Result<Plan, ToolError>;
    async fn get(&self, plan: &PlanId) -> Result<Option<Plan>, ToolError>;
    async fn list(&self, q: PlanQuery) -> Result<Page<Plan>, ToolError>;
    fn subscribe(&self) -> Subscription<Plan>;
    /// Direct path for read tools (no plan). Rejects non-read tools with NEEDS_PLAN.
    async fn call_read(&self, call: ToolCall) -> Result<ToolResult, ToolError>;
}

#[async_trait] pub trait AuditLog: Send + Sync {
    async fn append(&self, rec: AuditRecord) -> Result<AuditId, StoreError>;
    async fn query(&self, q: AuditQuery) -> Result<Page<AuditRecord>, StoreError>;
    async fn verify_chain(&self, from: Option<AuditId>) -> Result<ChainStatus, StoreError>;
}

#[async_trait] pub trait ConfigService: Send + Sync {
    fn get(&self, section: &str) -> Option<serde_json::Value>;
    async fn set(&self, section: &str, value: serde_json::Value, by: Actor) -> Result<ConfigChange, ConfigError>;
    fn watch(&self, section: &str) -> tokio::sync::watch::Receiver<serde_json::Value>;
}

pub trait StatusService: Send + Sync {
    fn status(&self) -> AgentStatus;          // capture state, modules, kill switch, metrics, versions
}

#[async_trait] pub trait LookupService: Send + Sync {
    fn contains(&self, list: &str, value: &str) -> bool;
    fn lists(&self) -> Vec<LookupInfo>;
    async fn update(&self, list: &str, entries: LookupUpdate, by: Actor) -> Result<LookupInfo, StoreError>;
}

pub trait CaptureControl: Send + Sync {
    /// Register interest in file activity; events for matching paths are emitted
    /// to the pipeline. Dropping the handle removes the interest.
    fn watch_files(&self, interest: FileInterest) -> Result<InterestHandle, CaptureError>;
    fn probes(&self) -> Vec<ProbeInfo>;                      // attached programs + status
    fn reattach(&self, probe: &str) -> Result<(), CaptureError>;
}

pub struct FileInterest {
    pub owner: String,                 // module id
    pub paths: Vec<PathBuf>,
    pub recursive: bool,
    pub kinds: FileKinds,              // create | modify | delete | rename | attrib | read
    pub sensitive_read: bool,          // emit file/access on reads
}
```

## Shared record types (also in `symbiot-contracts`)

`Event`, `Alert`, `Plan`, `PlanDraft`, `Step`, `ToolDescriptor`,
`ToolCall`, `ToolResult`, `ToolError`, `Actor`, `Role`, `Condition`
(rule-format §3), `Redaction`, `TrainingLabel` — generated from / matching
the JSON contracts. `AuditRecord`:

```rust
pub struct AuditRecord {
    pub id: AuditId,               // ULID
    pub at: Timestamp,
    pub actor: Actor,
    pub kind: AuditKind,           // ToolCall | PlanChange | Confirm | ConfigChange | Pairing | AiActivity | System
    pub subject: String,           // tool name, plan id, config section…
    pub input: serde_json::Value,  // redacted
    pub outcome: AuditOutcome,     // Ok | Denied(code) | Failed(code)
    pub detail: serde_json::Value, // redacted
    pub prev_hash: [u8; 32],       // hash chain (tamper-evident)
    pub hash: [u8; 32],
}
```

## Rules

1. No section may add a method to a trait it does not implement; changes go
   through the contract change rule.
2. Fakes in `symbiot-testkit` must behave like the contract (e.g. the fake
   `ActionService` enforces gates) so sections test realistic behavior.
3. Traits are object-safe and used as `Arc<dyn Trait>`.
