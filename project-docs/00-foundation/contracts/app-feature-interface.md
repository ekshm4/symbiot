# Contract: App Feature Interface

**Version:** 1.0.0 · **Status:** Draft-frozen · Added in Batch 3 (D-041)
**Used by:** every App section

App sections never import each other's code. Each section ships a
**feature module** and consumes shared **services** only through the
TypeScript interfaces below, defined in `app/src/contracts/` (built with the
mocks, before sections start). Fakes for every service live in
`app/src/testkit/`. Integration (99) registers the real feature modules and
service implementations.

## 1. Services and owners

| Service | Implemented by | Consumed by |
|---------|----------------|-------------|
| `AgentDirectory` / `AgentClient` | 02-backend/01-agent-connections (AgentClient) + 01-frontend/02-connections-ui (AgentDirectory) | every section that shows or changes Agent data |
| `ActionUI` | 01-frontend/04 action-confirm-ui | any section that proposes a change |
| `AiService` | 02-backend/02-ai-engine | user layer, feature views, canvas, coding agent |
| `Navigator`, `CommandRegistry`, `Notifier`, `SettingsStore`, `ThemeService` | 01-frontend/01 ui-shell | everyone |
| `WorkspaceService`, `TerminalService` | 02-backend/03-coding-runtime (WorkspaceService) + 01-frontend/06-terminal-and-coding-ui (TerminalService) | ai-layer (operator may open terminal blocks), canvas |

## 2. Feature module

```ts
export interface FeatureModule {
  id: string;                          // "user-layer", "canvas", …
  views?: ViewDef[];
  commands?: CommandDef[];             // appear in the command palette
  settings?: SettingsPanelDef[];
  slices?: SliceDef[];                 // Zustand slice creators (Entity-Handle adaptation)
  init?(ctx: AppContext): void | Promise<void>;
}

export interface ViewDef {
  id: string;                          // "globe"
  title: string;                       // "GLOBE"
  area: "main" | "canvas-mode" | "side-panel" | "modal";
  order: number;
  icon?: string;
  requires?: ("agent" | "ai" | "pro")[];
  component: React.ComponentType<{ ctx: AppContext }>;
}

export interface CommandDef {
  id: string; title: string; keywords: string[];
  when?: (ctx: AppContext) => boolean;
  run: (ctx: AppContext, args?: unknown) => void | Promise<void>;
  tool?: string;                       // if it maps to an Agent tool (P4)
}

export interface SliceDef {
  name: string;                        // unique; = owning view id
  create: StateCreator<any>;
  selectors: Record<string, (s: any) => unknown>;  // the only way other code reads it
}

export interface AppContext {
  agents: AgentDirectory; actions: ActionUI; ai: AiService;
  nav: Navigator; commands: CommandRegistry; notify: Notifier;
  settings: SettingsStore; theme: ThemeService;
  workspaces?: WorkspaceService; terminal?: TerminalService;
}
```

## 3. Agent access

```ts
export interface AgentDirectory {
  list(): AgentRef[];                  // {id, name, project, role, state}
  activeId(): string | null;
  setActive(id: string): void;
  get(id: string): AgentClient | null;
  onChange(cb: () => void): () => void;
}

export interface AgentClient {
  readonly id: string;
  readonly info: { hostname: string; version: string; role: "owner" | "viewer" };
  status(): AgentStatus;               // from system.status + system.push
  onStatus(cb: (s: AgentStatus) => void): () => void;
  call<T = unknown>(tool: string, args: object, opts?: { dryRun?: boolean; actor?: ActorType }): Promise<ToolResult<T>>;
  queryEvents(q: EventQuery): Promise<Page<Event>>;
  queryAlerts(q: AlertQuery): Promise<Page<Alert>>;
  subscribe(kind: "events" | "alerts" | "actions", where: Condition | null, onBatch: (items: any[], dropped: number) => void): () => void;
  plan(draft: PlanDraft, actor: ActorType): Promise<Plan>;
  confirm(planId: string, step: string | "all_remaining_non_destructive"): Promise<Plan>;  // always actor human
  cancel(planId: string): Promise<Plan>;
  tools(actor?: ActorType): Promise<ToolDescriptor[]>;
}
```

Types (`Event`, `Alert`, `Plan`, `ToolDescriptor`, `Condition`, …) are
generated from the JSON contracts into `app/src/contracts/types.ts`.

## 4. Actions UI

```ts
export interface ActionUI {
  /** Submit a draft to the Agent and show it in PlanView; resolves when shown. */
  propose(agentId: string, draft: PlanDraft, origin: { actor: ActorType; source: string; model?: string }): Promise<Plan>;
  open(agentId: string, planId: string): void;
  /** One-step convenience for UI buttons like "Block it". */
  proposeTool(agentId: string, tool: string, args: object, label: string, origin: { actor: ActorType; source: string }): Promise<Plan>;
}
```

Only `ActionUI` renders confirmation. No other section may call
`AgentClient.confirm`.

## 5. AI access

```ts
export interface AiService {
  available(role?: AiRole): boolean;                       // a model is configured for the role
  explain(target: ExplainTarget, opts?: { agentId?: string }): AsyncIterable<AiChunk>;
  ask(role: AiRole, input: AskInput): AsyncIterable<AiChunk>;
  draft<K extends DraftKind>(kind: K, input: DraftInput<K>): Promise<Draft<K>>;   // rule | policy | plan | command | labels
  onActivity(cb: (a: AiActivity) => void): () => void;
}

type ExplainTarget = { alert: Alert } | { event: Event } | { block: TerminalBlockRef } | { finding: Event };
type AiChunk = { type: "text"; text: string } | { type: "tool"; name: string; status: string }
             | { type: "model"; model: string; locality: "local" | "cloud" } | { type: "done" } | { type: "error"; code: string; message: string };
```

When `available()` is false, callers show the "No AI model added yet" empty
state from `design/motion-and-states.md` and never throw.

## 6. Rules

1. Sections read other sections' state only via exported selectors.
2. Every user action in a view is also a `CommandDef` (palette) and, if it
   changes an Agent, maps to a tool (P4).
3. Webview code never holds API keys or raw secrets; LLM HTTP calls happen in
   the Tauri Rust side (`02-backend/02-ai-engine`).
4. Adding a method to a service is a contract change.
