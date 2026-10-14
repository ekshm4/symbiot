// The shell: top bar, sidebar, content, status bar.
//
// The redesign moved navigation OUT of the title bar and into a sidebar
// grouped by section, which is what let the view list grow past four: a tab
// strip runs out of room at about six, and the product has ten screens.
//
// The layout is three rows — bar, body, bar — with the body a flex of sidebar
// and content. Both bars span the full width INCLUDING under the sidebar,
// because what the status bar says ("nothing leaves this machine") is true of
// the window and not of the content pane.
//
// It runs against the TESTKIT fake when no Agent is passed, so `npm run dev`
// works with nothing else running.

import { useCallback, useEffect, useMemo, useState } from "react";
import { ResizeBorders } from "./shell/TitleBar";
import { createThemeService } from "./shell/ThemeService";
import { createMemorySettings } from "./shell/settings";
import { TopBar } from "./shell/TopBar";
import { Sidebar } from "./shell/Sidebar";
import { createFakeWindowApi, type WindowApi } from "./shell/windowApi";
import { createViewRegistry } from "./shell/views";
import { createNavigator, initialView } from "./shell/Navigator";
import { useNavigatorShortcuts } from "./shell/shortcuts";
import { UserLayerView, userLayerViews } from "./features/user-layer";
import type { Alert } from "./features/user-layer/types";
import { createVisualViews, type VisualViewData } from "./features/visual/views";
import { useVisualData } from "./features/visual/useVisualData";
import { useActionRunner } from "./features/actions/ActionRunner";
import { AuditView } from "./features/audit/AuditView";
import { RulesView } from "./features/rules/RulesView";
import { useRulesData } from "./features/rules/useRulesData";
import { useAuditData } from "./features/audit/useAuditData";
import { HomeView } from "./features/home/HomeView";
import { useHomeData } from "./features/home/useHomeData";
import type { AiChunk, AiExplainer } from "./features/user-layer/types";
import { ViewHost } from "./shell/Tabs";
import { StatusBar } from "./features/status-bar/StatusBar";
import { EventStreamView } from "./features/event-stream/EventStreamView";
import { EmptyState } from "./ui/components";
import type { AgentClient, AgentStatus } from "./contracts/types";
import type { ActionsAgent, AuditRecord, ChainStatus } from "./features/actions/types";
import type { RuleRow } from "./features/rules/RulesView";

export interface AppProps {
  agent: AgentClient | null;
  windowApi?: WindowApi;
  closeToTray?: boolean;
  /**
   * The `actions.*` side of the Agent, for the confirm flow.
   *
   * Separate from `agent` because `AgentClient` carries only `tools.call`
   * and cannot reach a top-level JSON-RPC method. Null is a supported state,
   * not a missing dependency: the proposing buttons still render and say the
   * flow is not connected, which is what a user can act on — unlike a click
   * that does nothing.
   */
  actions?: ActionsAgent | null;
  /**
   * Read the alerts. Supplied by the host because it owns the transport —
   * `AgentClient` carries `tools.call` and cannot reach `alerts.query`, which
   * is a top-level method.
   *
   * Absent, the alerts screen falls back to `alerts.subscribe`, which an
   * Agent without alert tools refuses; the screen then says so rather than
   * showing an empty inbox.
   */
  pollAlerts?: () => Promise<readonly Alert[]>;
  /** Shown in the top bar's machine pill. */
  machineName?: string;
  /** Demo rows for the two screens that read through their own hooks. */
  demoAudit?: { records: readonly AuditRecord[]; chain: ChainStatus };
  demoRules?: readonly RuleRow[];
  /**
   * Stand-in data for the Globe and the Services Tree.
   *
   * Only for the demo run — the fake Agent answers no read tools, so without
   * this `npm run dev` renders an empty shell that no design can be judged
   * against. It is REPLACED by the Agent's own data the moment one answers,
   * never merged: a view showing half demo and half real would be the one
   * thing this App must never do.
   */
  demoVisual?: Partial<VisualViewData>;
}

/**
 * Supplies a LIVE `nowMs` to the alerts screen.
 *
 * ponytail: a 30 s interval, not a per-second one. The coarsest unit on screen
 * is the minute, so a faster tick re-renders the inbox for no visible change.
 */
function UserLayerNow({
  agent, ai, pollAlerts,
}: {
  agent: AgentClient | null;
  ai: AiExplainer;
  pollAlerts?: () => Promise<readonly Alert[]>;
}) {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const t = setInterval(() => setNow(Date.now()), 30_000);
    return () => clearInterval(t);
  }, []);
  return <UserLayerView agent={agent} nowMs={now} ai={ai} pollAlerts={pollAlerts} />;
}

export function App({
  agent, windowApi, closeToTray = false, actions = null, pollAlerts,
  machineName, demoVisual, demoAudit, demoRules,
}: AppProps) {
  const api = useMemo(() => windowApi ?? createFakeWindowApi(), [windowApi]);
  // One service for the window: the status bar's Dark and Pro toggles both
  // read and write it, and two instances would disagree about what is set.
  //
  // `createMemorySettings` for now — the toggles work for the session and are
  // forgotten on restart, because the App has no settings FILE yet. That is a
  // real limitation rather than a stub: the alternative is a toggle that
  // silently does nothing, and this one at least does what it says until the
  // window closes.
  const themeService = useMemo(
    () => createThemeService({ settings: createMemorySettings(), root: document.documentElement }),
    [],
  );
  const [status, setStatus] = useState<AgentStatus | null>(agent?.status() ?? null);
  const [collapsed, setCollapsed] = useState(false);

  // `Navigator` rather than a `useState`, which is what this was.
  //
  // It is the spec'd service (navigation-and-tabs behaviour 5): it records
  // history, so Alt+← and Alt+→ work, and it carries deep-link params, which
  // is how one screen opens another AT something — "show me this address on
  // the globe" rather than "show me the globe". It was built, tested and
  // reached by nothing.
  //
  // `initialView` seeds it from the window's hash, so a view is linkable.
  const nav = useMemo(
    () => createNavigator({ initial: { viewId: initialView() } }),
    [],
  );
  const [target, setTarget] = useState(() => nav.current());
  useEffect(() => nav.onChange(setTarget), [nav]);
  useNavigatorShortcuts({ nav });
  const activeId = target.viewId;

  useEffect(() => {
    if (!agent) {
      setStatus(null);
      return;
    }
    setStatus(agent.status());
    return agent.onStatus(setStatus);
  }, [agent]);

  // No model is configured in the shell yet, so this reports unavailable and
  // yields nothing. `available()` returning false is the case the spec names
  // ("callers must not throw"), and it is what the Explain button reads to
  // offer the AI-settings route instead of a dead control. A stub that
  // answered would be worse than no AI: it would be invented prose in the one
  // place the App promises it does not invent.
  const noModel = useMemo<AiExplainer>(
    () => ({
      available: () => false,
      explain: async function* (): AsyncIterable<AiChunk> {
        /* nothing: no model */
      },
    }),
    [],
  );

  // Live data for the Globe and the Services Tree.
  const live = useVisualData(agent);
  // The demo stands in only while NOTHING real has arrived. Once the Agent
  // answers, its data wins outright — the two are never merged, because a
  // view showing half demo and half real is indistinguishable from a broken
  // one.
  const visual = useMemo(() => {
    // The caller decides this is a demo run — `main.tsx` passes nothing when
    // a bridge is present. Here the only question is whether anything real
    // has arrived yet, and the moment it has, the Agent's data wins outright.
    const nothingReal =
      live.data.destinations.length === 0 && live.data.rollups.length === 0;
    return demoVisual && nothingReal ? { data: { ...live.data, ...demoVisual } } : live;
  }, [demoVisual, live]);

  // The other end of `ActionUi`: proposal -> plan -> confirm dialog ->
  // outcome. With no `actions` client the runner still mounts and reports
  // that nothing is connected when a button is pressed, which is the honest
  // failure — a user learns why instead of watching a click do nothing.
  const action = useActionRunner(actions);

  const liveAudit = useAuditData(actions);
  const liveRules = useRulesData(agent);
  // Same rule as the visual demo: the caller decides it is a demo run, and
  // the stand-in applies only while nothing real has arrived.
  const audit = demoAudit && liveAudit.records.length === 0
    ? { ...demoAudit, error: null }
    : liveAudit;
  const rules = demoRules && liveRules.rules.length === 0
    ? { rules: demoRules, error: null }
    : liveRules;

  // What the Home screen counts, and what the sidebar badges.
  const home = useHomeData(agent, { status, visual: visual.data, pollAlerts });

  const goto = useCallback(
    (id: string, params?: Record<string, string>) => nav.go(id, params),
    [nav],
  );

  const registry = useMemo(() => {
    const r = createViewRegistry();

    // OVERVIEW — the screen the window opens on. It answers "is this machine
    // all right" before anything asks the user to go looking.
    r.register({
      id: "home",
      title: "Home",
      area: "main",
      order: 0,
      section: "Overview",
      render: () => <HomeView data={home} onOpen={goto} />,
    });

    // SEE — what the machine is doing.
    r.registerAll(createVisualViews({ ...visual.data, actionUi: action.ui }));

    r.register({
      id: "stream",
      title: "Event stream",
      area: "main",
      // After the Globe and the tree: the design puts the raw feed last in
      // SEE, because it is where you go when the summaries were not enough.
      order: 45,
      section: "See",
      render: () =>
        agent ? (
          <EventStreamView agent={agent} />
        ) : (
          <EmptyState title="No Agent connected">
            <p className="t-body" style={{ color: "var(--mut)" }}>
              Nothing is being recorded. The App is waiting for `symbiotd`.
            </p>
          </EmptyState>
        ),
    });

    r.register({
      id: "rules",
      title: "Rules",
      area: "main",
      order: 55,
      section: "Act",
      render: () => <RulesView rules={rules.rules} error={rules.error} />,
    });

    r.register({
      id: "audit",
      title: "Audit log",
      area: "main",
      order: 60,
      section: "Act",
      render: () => (
        <AuditView records={audit.records} chain={audit.chain} error={audit.error} />
      ),
    });

    // ACT — what needs the user.
    r.registerAll(
      userLayerViews(() => (
        // `nowMs` is read at RENDER, not captured when the registry is built.
        // `Date.now()` in the factory froze every relative time on the page at
        // the moment the App started, so "2 minutes ago" stayed 2 minutes ago
        // for the rest of the session.
        <UserLayerNow agent={agent} ai={noModel} pollAlerts={pollAlerts} />
      )),
    );

    return r;
  }, [agent, noModel, visual.data, action.ui, pollAlerts, home, goto, audit, rules]);

  const views = useMemo(() => registry.visible("main", new Set()), [registry]);

  // A view that was registered and then went away (a feature failed to
  // register) would leave `activeId` pointing at nothing, so the host falls
  // back to the first view rather than rendering a blank pane.
  const active = views.some((v) => v.id === activeId) ? activeId : views[0]?.id ?? "";

  return (
    <div
      style={{
        display: "flex",
        flexDirection: "column",
        height: "100vh",
        overflow: "hidden",
        background: "var(--bg)",
      }}
    >
      <ResizeBorders api={api} />
      <TopBar
        api={api}
        closeToTray={closeToTray}
        machine={machineName ?? (agent ? `this machine · ${agent.info.hostname}` : undefined)}
        alertCount={home.needYou}
        onOpenAlerts={() => goto("alerts")}
      />

      <div style={{ display: "flex", flex: 1, minHeight: 0 }}>
        <Sidebar
          views={views}
          activeId={active}
          onSelect={goto}
          badges={home.badges}
          collapsed={collapsed}
          onToggleCollapse={() => setCollapsed((c) => !c)}
        />
        <main
          style={{
            flex: 1,
            minWidth: 0,
            overflow: "auto",
            background: "var(--bg)",
          }}
        >
          <ViewHost registry={registry} activeId={active} onSelect={goto} />
          {/* The confirm dialog, the denial and the outcome all land here:
              inside `main`, so they sit with the screen that proposed. */}
          {action.overlay}
        </main>
      </div>

      <StatusBar
        status={status}
        reconnect={agent ? null : "no Agent configured"}
        // Behaviour 3's badge is rendered only from SUPPLIED facts, never
        // defaulted: "nothing leaves this machine" is the one claim a user
        // cannot check for themselves, so a caller that forgot to pass these
        // gets no badge rather than a reassuring one. Both are false today
        // because no cloud model and no remote Agent are configured.
        outbound={{ cloudModels: [], remoteAgents: [] }}
        theme={themeService}
        onProposeCapture={
          agent
            ? (next) =>
                action.ui.proposeTool({
                  tool: `capture.${next}`,
                  args: {},
                  describe:
                    next === "pause" ? "Pause recording" : "Resume recording",
                  proposedBy: "user",
                })
            : undefined
        }
      />
    </div>
  );
}
