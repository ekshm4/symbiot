# Graph Report - symbiot  (2026-10-08)

## Corpus Check
- 194 files · ~198,484 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 16 file(s) not represented in the graph (top: (none) 10, .css 2, .toml 1)

## Summary
- 1955 nodes · 4052 edges · 101 communities (78 shown, 23 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 116 edges (avg confidence: 0.86)
- Token cost: 94,890 input · 0 output

## Community Hubs (Navigation)
- Agent · Toolapi
- Tools · Project
- App · Composites
- App · Fakeagent
- Agent · Normalize
- Agent · Health
- App · Types
- Agent · Redact
- App · Package
- App · Types
- App · Socketrpc
- Agent · Store
- App · Src
- App · Primitives
- Agent · Symbiot
- Agent · Config
- App · Arcs
- App · Answerview
- App · Store
- App · Types
- App · Controller
- Agent · Queue
- Tools · Src
- Agent · Cliout
- App · Format
- App · Views
- App · Onboarding
- Shared · Src
- App · Statusbar
- App · Types
- App · Settings
- Agent · Capture
- Agent · Subs
- Agent · Runtime
- App · Fixtures
- App · Globe
- App · Readme
- App · Buffer
- App · Slice
- App · Windowapi
- Tauri · Tauri.Conf
- App · Components
- App · Tsconfig
- Agent · Runtime
- eBPF probe · Src
- AGENTS.md · Agents
- App · Risk
- App · Views
- eBPF · Src
- Agent · Runtime Behaviours
- Agent · Pipeline Order
- App · Components
- App · Globepanels
- App · Against Mock Agent
- Agent · Ebpf Capture
- eBPF probe · Offset Parsing
- App · Against Symbiotd
- eBPF probe · Src
- BUILD-STATUS.md · Build Status
- App · Themeservice
- App · Shortcuts
- App · Windowapi
- BUILD-STATUS.md · Build Status
- BUILD-STATUS.md · Build Status
- App · Navigator
- App · Readme
- App · Fieldtree
- BUILD-STATUS.md · Build Status
- Misc
- eBPF · Src
- Agent · Runtime Inc1
- Tauri · Src
- Agent · Pipeline
- eBPF · Src
- Agent · Subs
- Tauri · Default
- Misc
- App · Plancard
- Packaging · Ebpf Wired
- Packaging · Inc0
- Agent · Runtime
- Packaging · Preflight
- eBPF probe · Cargo
- Packaging · Run Acceptance
- Tools · Tauri Sdk
- eBPF · Src
- eBPF · Src
- Packaging · Ebpf
- Tools · App
- App · Cargo
- Tools · Cargo
- Tauri · Cargo

## God Nodes (most connected - your core abstractions)
1. `react` - 31 edges
2. `vitest` - 30 edges
3. `Button()` - 30 edges
4. `AgentClient` - 29 edges
5. `FakeAgentClient` - 29 edges
6. `SymbiotEvent` - 28 edges
7. `EventQueue` - 25 edges
8. `@testing-library/react` - 25 edges
9. `Alert` - 25 edges
10. `Health` - 24 edges

## Surprising Connections (you probably didn't know these)
- `Running is not compiling is not type-checking` --semantically_similar_to--> `tsconfig typecheck covered zero .tsx files`  [INFERRED] [semantically similar]
  app/README.md → BUILD-STATUS.md
- `glibc 2.38 floor from __isoc23_strtol` --semantically_similar_to--> `One std::process::Command raised the glibc floor to 2.39`  [INFERRED] [semantically similar]
  BUILD-STATUS.md → packaging/README.md
- `event.id must be a monotonic ULID` --semantically_similar_to--> `event.sequence must be monotonic in delivery order`  [INFERRED] [semantically similar]
  BUILD-STATUS.md → tools/fixtures/README.md
- `P3 source-scan guard in assistant.test.tsx` --semantically_similar_to--> `agent-client has no Tauri or webview dependency`  [INFERRED] [semantically similar]
  BUILD-STATUS.md → app/agent-client/README.md
- `The fakes refuse capabilities they do not have` --semantically_similar_to--> `Unimplemented methods return NOT_FOUND, never an empty success`  [INFERRED] [semantically similar]
  app/README.md → tools/mocks/mock-agent/README.md

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Increment 0 agent-client behaviour subset (1, 2, 4, 5)** — app_agent_client_readme_behaviour_1_handshake, app_agent_client_readme_behaviour_2_method_mapping, app_agent_client_readme_pushbatcher, app_agent_client_readme_timeout_grace, app_agent_client_readme_agentclient [EXTRACTED 1.00]
- **Refuse rather than fake a capability** — app_readme_fakes_refuse, tools_mocks_mock_agent_readme_not_found_refusal, app_readme_fixture_loader, packaging_readme_versioned_depends, build_status_json_schema_subset, tools_dev_readme_check_bridge [INFERRED 0.85]
- **CO-RE-free eBPF capture via tracepoint format offsets** — build_status_no_core_in_aya, build_status_parse_offset, build_status_inet_sock_set_state, build_status_udp_dns_syscall_tracepoints, build_status_behaviour_3_two_tracepoints, build_status_byte_totals_kprobes, build_status_accept_softirq_trap [EXTRACTED 1.00]

## Communities (101 total, 23 thin omitted)

### Community 0 - "Agent · Toolapi"
Cohesion: 0.05
Nodes (46): ACTION_CATEGORIES, ACTOR_TYPES, check_supported_schema(), DisabledTool, ptr(), REQUIRED_FIELDS, SUPPORTED_KEYWORDS, ToolRegistry (+38 more)

### Community 1 - "Tools · Project"
Cohesion: 0.06
Nodes (30): rpc(), a_p0_is_admitted_over_the_rate_limit_while_there_is_room(), drain_returns_highest_priority_first(), emit_returns_in_under_5us_p99(), ev(), no_report_before_the_interval_elapses(), shedding_is_reported_every_interval_when_there_are_drops(), sustained_intake_over_the_rate_limit_sheds_but_bursts_are_admitted() (+22 more)

### Community 2 - "App · Composites"
Cohesion: 0.04
Nodes (64): Button(), AlertCard(), AlertCardProps, AlertSummary, CanvasEdge(), CanvasEdgeProps, CanvasNode(), CanvasNodeData (+56 more)

### Community 3 - "App · Fakeagent"
Cohesion: 0.06
Nodes (22): ActorType, AgentDirectory, AgentRef, AgentStatus, Condition, EventQuery, Page, ToolDescriptor (+14 more)

### Community 4 - "Agent · Normalize"
Cohesion: 0.06
Nodes (36): A32, allowed_types(), get_path(), is_envelope_path(), MAX_EVENT_BYTES, Normalizer, Reject, MissingField (+28 more)

### Community 5 - "Agent · Health"
Cohesion: 0.08
Nodes (31): CaptureState, Capturing, Paused, CPU_BUDGET_PCT, CPU_BUDGET_WINDOW, Health, Inner, Latencies (+23 more)

### Community 6 - "App · Types"
Cohesion: 0.08
Nodes (40): AnswerModel, localityOf(), ModelSettings(), ModelSettingsProps, NO_MODELS_TEXT, PLAIN_LANGUAGE_NOTE, plainError(), ProviderDraft (+32 more)

### Community 7 - "Agent · Redact"
Cohesion: 0.06
Nodes (32): CUSTOM_RULES_MAX, CustomRule, every_listed_prefix_is_actually_matched(), header_is_secret(), is_token_byte(), looks_like_google_key(), looks_like_jwt(), MASK (+24 more)

### Community 8 - "App · Package"
Cohesion: 0.05
Nodes (42): dependencies, react, react-dom, @tauri-apps/api, zustand, description, devDependencies, jsdom (+34 more)

### Community 9 - "App · Types"
Cohesion: 0.07
Nodes (29): ActionCategory, AgentClient, EventCategory, EventKind, EventOutcome, ModuleHealth, SymbiotEvent, ToolEffect (+21 more)

### Community 10 - "App · Socketrpc"
Cohesion: 0.06
Nodes (21): bad, bridgeProc, codeOf(), HELLO, HERE, ok, PORT, REPO (+13 more)

### Community 11 - "Agent · Store"
Cohesion: 0.09
Nodes (20): EventStore, KEY_BYTES, load_or_create_key(), Migration, MIGRATIONS, StoreError, Db, Io (+12 more)

### Community 12 - "App · Src"
Cohesion: 0.11
Nodes (13): AgentClient, AgentError, AgentInfo, BATCH_INTERVAL, BATCH_MAX, DEFAULT_TOOL_TIMEOUT, interpret(), major_of() (+5 more)

### Community 13 - "App · Primitives"
Cohesion: 0.06
Nodes (37): AgentHealthStripProps, badgeStyle(), BG, CachedLabelProps, CLOUD_MODEL_NOTE, FG, HistoryBadgeProps, HistoryRecord (+29 more)

### Community 14 - "Agent · Symbiot"
Cohesion: 0.11
Nodes (26): arg(), CGroup, Client, cmd_doctor(), cmd_events_tail(), cmd_status(), DEFAULT_SOCKET, fail() (+18 more)

### Community 15 - "Agent · Config"
Cohesion: 0.10
Nodes (25): ApiConfig, apply_section(), AuditRecord, CaptureConfig, Config, ConfigError, Parse, DEFAULT_PATH (+17 more)

### Community 16 - "App · Arcs"
Cohesion: 0.13
Nodes (33): ARC_LINGER_MS, ArcBundle, ArcMark, arcMarks(), arcPhase, BUNDLE_SECTORS, bundleArcs(), counters (+25 more)

### Community 17 - "App · Answerview"
Cohesion: 0.12
Nodes (27): Answer, AnswerView(), AnswerViewProps, CACHED_ANSWER_NOTE, emptyAnswer(), evidenceKey(), FLAGGED_DATA_NOTE, HELPFUL_PROMPT (+19 more)

### Community 18 - "App · Store"
Cohesion: 0.08
Nodes (17): createAppStore(), CreateStoreOptions, DuplicateSliceError, RootState, SliceDef, SliceHandle, Store, captureSlice (+9 more)

### Community 19 - "App · Types"
Cohesion: 0.13
Nodes (23): AlertCard(), AlertCardProps, ExplainState, NO_MODEL_TEXT, AlertFeedOptions, EMPTY_INBOX_TEXT, InboxProps, LiveInboxProps (+15 more)

### Community 20 - "App · Controller"
Cohesion: 0.10
Nodes (20): AssistantPanelProps, ContextChipsProps, AssistantController, AssistantState, AssistantTab, createAssistantController(), AskAboutThis(), AskAboutThisProps (+12 more)

### Community 21 - "Agent · Queue"
Cohesion: 0.11
Nodes (9): DropCounts, EventQueue, Inner, Priority, priority_of(), P0, P1, P2 (+1 more)

### Community 22 - "Tools · Src"
Cohesion: 0.15
Nodes (20): AGENT_VERSION, arg(), Cfg, Conn, err(), Ev, events_query(), flag() (+12 more)

### Community 23 - "Agent · Cliout"
Cohesion: 0.11
Nodes (21): alert_show(), error_block(), hint_for(), integrity_line(), MAX_STATUS_LINES, plan_block(), render_cell(), risk_label() (+13 more)

### Community 24 - "App · Format"
Cohesion: 0.21
Nodes (24): AppNameMap, basename(), CATEGORY_PLAIN, countryName(), DestinationLike, escapeForRegExp(), exactTime(), fillUnknowns() (+16 more)

### Community 25 - "App · Views"
Cohesion: 0.20
Nodes (18): App(), USER_LAYER_FEATURE_ID, UserLayerViewFactory, userLayerViews(), createVisualViews(), EMPTY_VISUAL_DATA, visualViews, Tabs() (+10 more)

### Community 26 - "App · Onboarding"
Cohesion: 0.15
Nodes (21): AgentPresence, AgentStep(), AiStep(), HERO_SUBTITLE, HERO_TITLE, ModeChoice(), ModeStep(), NO_MODEL_TEXT (+13 more)

### Community 27 - "Shared · Src"
Cohesion: 0.08
Nodes (23): ARG_SLOT, ARG_SLOTS, ARGS_LEN, CFG_EXEC_FILENAME_OFF, CFG_EXIT_PID_OFF, CFG_EXITGROUP_CODE_OFF, CFG_FORK_CHILD_PID_OFF, CFG_FORK_PARENT_PID_OFF (+15 more)

### Community 28 - "App · Statusbar"
Cohesion: 0.14
Nodes (17): CaptureState, PAUSED_BANNER_TEXT, PausedBanner(), PausedBannerProps, base, NEXT_THEME_LABEL, OutboundFacts, Shown (+9 more)

### Community 29 - "App · Types"
Cohesion: 0.14
Nodes (17): TREE, flatten(), Row, ServicesTree(), ServicesTreeProps, GeoPoint, ProcessAlert, ProcessNode (+9 more)

### Community 30 - "App · Settings"
Cohesion: 0.13
Nodes (15): createMemorySettings(), MemorySettings, SETTING, SETTING_DEFAULTS, settingOr(), SettingsStore, createThemeService(), ResolvedTheme (+7 more)

### Community 31 - "Agent · Capture"
Cohesion: 0.19
Nodes (10): end_event(), Proc, ProcessCapture, read_one(), read_proc(), scan(), Source, Ebpf (+2 more)

### Community 32 - "Agent · Subs"
Cohesion: 0.16
Nodes (5): Filter, All, Categories, Subscription, SubscriptionSet

### Community 33 - "Agent · Runtime"
Cohesion: 0.11
Nodes (13): end_event(), EXIT_ALREADY_RUNNING, EXIT_SHUTDOWN_HUNG, EXIT_UNSUPPORTED_KERNEL, flock(), kernel_release(), LOCK_EX, LOCK_NB (+5 more)

### Community 34 - "App · Fixtures"
Cohesion: 0.17
Nodes (14): UndoToast(), UndoToastProps, BASE, FLAGGED_NEW, PRIVATE, ROLLUPS, SEEN_BEFORE, WATCHED (+6 more)

### Community 35 - "App · Globe"
Cohesion: 0.12
Nodes (17): dest(), HOME, GEO_MISSING_BANNER, LOCAL_GEOIP_NOTE, FakeXhr, GEO, globeCss, grid() (+9 more)

### Community 36 - "App · Readme"
Cohesion: 0.13
Nodes (12): app/src/contracts/types.ts — frozen contract types, Testkit fixture loader, app/src/testkit — fake AgentClient and AgentDirectory, tools/fixtures — shared sample data, JSONL streams with a stripped _t_ms offset, event.sequence must be monotonic in delivery order, quiet_day agent identity (ek-laptop, v0.1.0), quiet_day scenario (+4 more)

### Community 37 - "App · Buffer"
Cohesion: 0.24
Nodes (15): BUFFER_MAX, createBuffer(), newCount(), pacedSlice(), pause(), receive(), resume(), StreamBufferState (+7 more)

### Community 38 - "App · Slice"
Cohesion: 0.22
Nodes (16): AlertFeed, notifyNewActNow(), useAlertFeed(), Inbox(), LiveInbox(), alertsSlice, AlertsState, inboxOrder() (+8 more)

### Community 39 - "App · Windowapi"
Cohesion: 0.15
Nodes (14): agent, bridge, clampSize(), ResizeEdge, restoreWindowState(), SavedWindowState, WINDOW_DEFAULTS, WindowPosition (+6 more)

### Community 40 - "Tauri · Tauri.Conf"
Cohesion: 0.11
Nodes (17): app, security, windows, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+9 more)

### Community 41 - "App · Components"
Cohesion: 0.12
Nodes (12): ALL, SRC, TOKENS, tokensCss, walk(), BLOCKS, SHELL, TABLE_PROPS (+4 more)

### Community 42 - "App · Tsconfig"
Cohesion: 0.11
Nodes (17): compilerOptions, allowImportingTsExtensions, forceConsistentCasingInFileNames, jsx, lib, module, moduleResolution, noEmit (+9 more)

### Community 43 - "Agent · Runtime"
Cohesion: 0.13
Nodes (13): shutdown_order(), Stage, Config, Executor, KernelCheck, Lock, Modules, Pipeline (+5 more)

### Community 44 - "eBPF probe · Src"
Cohesion: 0.21
Nodes (5): ProbeError, Ebpf, Io, Offset, Probes

### Community 45 - "AGENTS.md · Agents"
Cohesion: 0.14
Nodes (7): Hard lines P1 P2 P3 P5 P6 P11, Contradictory AI engine paths in the specs, 02-ai-engine source, never executed, CLAUDE.md pointer to AGENTS.md, Symbiot (code repo), symbiot-docs (source of truth), Symbiot Tauri App

### Community 46 - "App · Risk"
Cohesion: 0.33
Nodes (12): countsOf(), LiveOverallStatus(), OverallStatus(), OverallStatusProps, countsByRisk(), openAlerts(), overallLine(), RISK_LEVELS (+4 more)

### Community 47 - "App · Views"
Cohesion: 0.14
Nodes (7): entriesFor(), Entry, JumpMenu(), JumpMenuProps, ViewHostProps, SectionDef, ViewRegistry

### Community 48 - "eBPF · Src"
Cohesion: 0.27
Nodes (11): bump(), CFG, cfg_off(), LICENSE, sched_process_exec(), sched_process_exit(), sched_process_fork(), signal_generate() (+3 more)

### Community 49 - "Agent · Runtime Behaviours"
Cohesion: 0.16
Nodes (6): check_kernel(), parse_kernel(), an_old_kernel_or_missing_btf_is_refused_with_a_reason_naming_the_requirement(), the_lock_is_exclusive_and_released_when_the_holder_drops(), the_lock_survives_the_file_already_existing(), tmp()

### Community 50 - "Agent · Pipeline Order"
Cohesion: 0.23
Nodes (9): a_batch_is_queryable_once_the_turn_completes(), a_filtered_subscription_only_receives_what_it_asked_for(), a_process_event(), a_rejected_event_is_neither_stored_nor_published(), one_turn_takes_at_most_the_batch_maximum(), Rig, subscribers_receive_the_enriched_event_not_the_raw_one(), turn() (+1 more)

### Community 51 - "App · Components"
Cohesion: 0.15
Nodes (13): ContextChips(), ADDABLE_CONTEXT, ButtonProps, ChipProps, EmptyStateProps, IconButton(), IconButtonProps, PillProps (+5 more)

### Community 52 - "App · Globepanels"
Cohesion: 0.22
Nodes (13): endpointRowText(), EndpointSort, GlobePanels(), GlobePanelsProps, PanelTab, RiskBadge(), searchEndpoints(), sortEndpoints() (+5 more)

### Community 53 - "App · Against Mock Agent"
Cohesion: 0.23
Nodes (9): a_closed_connection_fails_waiters_rather_than_hanging(), a_request_that_never_answers_times_out_with_TIMEOUT(), hello_handshake_reports_agent_identity(), methods_map_to_tool_api_and_preserve_codes(), Mock, repo_root(), role_is_taken_from_the_handshake(), start_mock() (+1 more)

### Community 54 - "Agent · Ebpf Capture"
Cohesion: 0.21
Nodes (5): main(), argv(), cstr(), lineage(), EbpfCapture

### Community 55 - "eBPF probe · Offset Parsing"
Cohesion: 0.15
Nodes (3): PROCESS_EXEC, PROCESS_FORK, SIGNAL_GENERATE

### Community 56 - "App · Against Symbiotd"
Cohesion: 0.23
Nodes (7): Agent, error_codes_survive_the_round_trip_from_the_real_agent(), real_events_reach_the_app_live_and_in_the_store(), repo_root(), start_agent(), status_and_tools_come_back_in_the_shapes_the_app_expects(), the_app_client_handshakes_with_the_real_agent()

### Community 57 - "eBPF probe · Src"
Cohesion: 0.21
Nodes (7): ATTACHMENTS, field_offset(), load(), OBJECT, parse_offset(), prime_lineage(), short_name()

### Community 58 - "BUILD-STATUS.md · Build Status"
Cohesion: 0.23
Nodes (4): D-061 validation gate, Increment 0 walking skeleton, Redaction behaviour 7 — 20 microsecond p99 budget, packaging/run-acceptance.sh — rootless VM harness

### Community 60 - "App · Shortcuts"
Cohesion: 0.30
Nodes (9): Host(), view(), createNavigator(), NavigatorOptions, NavTarget, nextTabIndex(), TabShortcutOptions, useNavigatorShortcuts() (+1 more)

### Community 61 - "App · Windowapi"
Cohesion: 0.20
Nodes (4): AppProps, EDGES, TitleBarProps, WindowApi

### Community 62 - "BUILD-STATUS.md · Build Status"
Cohesion: 0.24
Nodes (5): Byte totals via optional tcp_sendmsg/tcp_cleanup_rbuf kprobes, exit_group_seen per-pid disambiguation, TCP capture via sock/inet_sock_set_state, parse_offset — runtime tracepoint offset resolution, UDP and DNS via syscall tracepoints

### Community 63 - "BUILD-STATUS.md · Build Status"
Cohesion: 0.20
Nodes (6): arm64 unverified (D-078), D-072 systemd hardening directives, ebpf-process capture, ebpf.sh and ebpf-wired.sh acceptance scripts, eBPF kernel acceptance matrix, systemd/symbiotd.service

### Community 65 - "App · Readme"
Cohesion: 0.33
Nodes (6): AgentClient (app/agent-client), Behaviour 1 — handshake, refuse unknown protocol major, Behaviour 2 — methods map 1:1 to the Tool API, error code preserved, PushBatcher — behaviour 4 subscription batching, tools/dev/bridge.mjs — Unix socket over HTTP, npm run check:bridge — 30 checks against the real Agent

### Community 66 - "App · Fieldtree"
Cohesion: 0.42
Nodes (8): Redaction, Branch(), FieldTree(), FieldTreeProps, isBranch(), Leaf(), reasonFor(), RedactedValue()

### Community 67 - "BUILD-STATUS.md · Build Status"
Cohesion: 0.22
Nodes (5): D-071 status over the socket, never by reading the store, build-deb.sh script, D-057 — no demo code or fixtures in the package, debian/postrm purge, symbiotd Agent (Rust)

### Community 69 - "eBPF · Src"
Cohesion: 0.25
Nodes (6): ProcEventPod, ProcEvent, ARGS_SCRATCH, ArgsBuf, SCRATCH, STATS

### Community 71 - "Agent · Runtime Inc1"
Cohesion: 0.46
Nodes (5): bin(), export_descriptors(), sighup_reload(), sighup_with_a_broken_config_keeps_the_running_one(), tmpdir()

### Community 72 - "Tauri · Src"
Cohesion: 0.46
Nodes (4): install_tray(), reveal(), run(), window_close()

### Community 73 - "Agent · Pipeline"
Cohesion: 0.33
Nodes (3): BATCH_MAX, pump(), PumpStats

### Community 74 - "eBPF · Src"
Cohesion: 0.33
Nodes (5): PendingExit, ProcInfo, PENDING_ARGS, PENDING_EXIT, PROCS

### Community 75 - "Agent · Subs"
Cohesion: 0.33
Nodes (4): BATCH_MAX, BATCH_MS, BUFFER_MAX, MAX_PER_CLIENT

### Community 76 - "Tauri · Default"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 78 - "App · Plancard"
Cohesion: 0.50
Nodes (4): PlanCard(), PlanDraftCardProps, PlanDraftStep, Panel()

### Community 79 - "Packaging · Ebpf Wired"
Cohesion: 0.70
Nodes (4): log(), mark(), rpc(), ebpf-wired.sh script

### Community 80 - "Packaging · Inc0"
Cohesion: 0.60
Nodes (4): DEBIAN_FRONTEND, mark(), say(), inc0.sh script

### Community 81 - "Agent · Runtime"
Cohesion: 0.50
Nodes (4): KernelVerdict, NoBtf, Ok, TooOld

### Community 83 - "eBPF probe · Cargo"
Cohesion: 0.67
Nodes (4): ebpf-probe, symbiotd, symbiotd-common, symbiotd-ebpf

## Knowledge Gaps
- **396 isolated node(s):** `OBJECT`, `Ebpf`, `Offset`, `Io`, `ATTACHMENTS` (+391 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 716 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **23 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `react` connect `App · Views` to `App · Composites`, `App · Types`, `App · Package`, `App · Types`, `App · Primitives`, `App · Arcs`, `App · Answerview`, `App · Store`, `App · Types`, `App · Controller`, `App · Onboarding`, `App · Statusbar`, `App · Types`, `App · Fixtures`, `App · Buffer`, `App · Slice`, `App · Windowapi`, `App · Views`, `App · Components`, `App · Globepanels`, `App · Shortcuts`, `App · Windowapi`, `App · Fieldtree`, `App · Plancard`?**
  _High betweenness centrality (0.052) - this node is a cross-community bridge._
- **What connects `OBJECT`, `Ebpf`, `Offset` to the rest of the system?**
  _396 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Agent · Toolapi` be split into smaller, more focused modules?**
  _Cohesion score 0.052289815447710185 - nodes in this community are weakly interconnected._
- **Why does `CaptureConfig` connect `Agent · Config` to `Agent · Redact`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Should `Tools · Project` be split into smaller, more focused modules?**
  _Cohesion score 0.0579476861167002 - nodes in this community are weakly interconnected._
- **Why does `CustomRule` connect `Agent · Redact` to `Agent · Config`?**
  _High betweenness centrality (0.024) - this node is a cross-community bridge._
- **Should `App · Composites` be split into smaller, more focused modules?**
  _Cohesion score 0.03934871099050204 - nodes in this community are weakly interconnected._