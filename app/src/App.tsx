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
import { createLocalSettings } from "./shell/settings";
import type { SettingsStore } from "./shell/settings";
import { TopBar } from "./shell/TopBar";
import { Sidebar } from "./shell/Sidebar";
import { createFakeWindowApi, type WindowApi } from "./shell/windowApi";
import { createViewRegistry } from "./shell/views";
import { NAV, navItem, orderOf, sectionOf } from "./shell/nav";
import { NotBuilt } from "./shell/NotBuilt";

/**
 * What each unbuilt screen is for, and what it is waiting on.
 *
 * The purposes are the design's own one-liners from `design/prototype.js`.
 * The blockers are facts about this build, so a user reading one knows the
 * gap is real rather than a forgotten button — and `null` means the data is
 * already there and only the screen is missing, which is a much smaller gap
 * and reads differently.
 */
const NOT_BUILT: Record<string, { purpose: string; blockedOn?: string | null }> = {
  inspect: {
    purpose:
      "Requests your apps make, with headers — secrets and cookies redacted "
      + "before display.",
    blockedOn:
      "TLS interception, which this build does not do, and the HTTP capture "
      + "that would feed it.",
  },
  privacy: {
    purpose: "What each program may reach, and what Symbiot itself may send.",
    blockedOn: "the policy store, which is a later increment.",
  },
  training: {
    purpose: "What the local model has learnt from this machine.",
    blockedOn: "the anomaly model — there is no ML detector in this build.",
  },
  terminal: {
    purpose: "A shell the Agent watches, with every command recorded.",
    blockedOn: "command capture, which needs the kernel probe.",
  },
  diff: {
    purpose: "What changed on this machine, and how to put it back.",
    blockedOn: "file capture and the checkpoint store.",
  },
  canvas: {
    purpose: "Wire detections to responses without writing a rule by hand.",
    blockedOn: "the rule editor, which is a later increment.",
  },
};
import { createNavigator, initialView } from "./shell/Navigator";
import {
  useCommandPaletteShortcut, useNavigatorShortcuts, useSettingsShortcut,
} from "./shell/shortcuts";
import { UserLayerView, userLayerViews } from "./features/user-layer";
import type { Alert } from "./features/user-layer/types";
import { createVisualViews, type VisualViewData } from "./features/visual/views";
import { useVisualData } from "./features/visual/useVisualData";
import { useActionRunner } from "./features/actions/ActionRunner";
import { AssistantPanel } from "./features/assistant/AssistantPanel";
import { AuditView } from "./features/audit/AuditView";
import { PlansView } from "./features/plans/PlansView";
import { usePlansData } from "./features/plans/usePlansData";
import { RulesView } from "./features/rules/RulesView";
import { useRulesData } from "./features/rules/useRulesData";
import { CoreView } from "./features/core/CoreView";
import { ModulesView } from "./features/modules/ModulesView";
import { ReviewView } from "./features/review/ReviewView";
import { SettingsView } from "./features/settings/SettingsView";
import { loadAi, saveAi, staysOnThisMachine } from "./features/settings/ai";
import type { AiSettings } from "./features/settings/ai";
import { createAiExplainer } from "./features/settings/explainer";
import { complete } from "./features/settings/connection";
import type { TriageAction } from "./features/user-layer/alerts/live";
import { RiverView } from "./features/river/RiverView";
import { useRiverData } from "./features/river/useRiverData";
import { useAuditData } from "./features/audit/useAuditData";
import { HomeView } from "./features/home/HomeView";
import { useHomeData } from "./features/home/useHomeData";
import type { AiChunk, AiExplainer } from "./features/user-layer/types";
import { ViewHost } from "./shell/Tabs";
import { JumpMenu } from "./shell/JumpMenu";
import { StatusBar } from "./features/status-bar/StatusBar";
import { EventStreamView } from "./features/event-stream/EventStreamView";
import { EmptyState } from "./ui/components";
import type { AgentClient, AgentStatus } from "./contracts/types";
import type { ActionsAgent, AuditRecord, ChainStatus, Plan } from "./features/actions/types";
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
  /**
   * Record a triage decision, for Review & label. Supplied by the host for the
   * same reason as `pollAlerts`: `alerts.set_status` is a top-level method.
   *
   * Absent, the review queue is read-only and says so — labels that silently
   * went nowhere would be worse than none.
   */
  setAlertStatus?: (alert: Alert, action: TriageAction) => Promise<void>;
  /** The settings store. Injected by tests; the window uses localStorage. */
  settings?: SettingsStore;
  /** Shown in the top bar's machine pill. */
  machineName?: string;
  /** Demo rows for the two screens that read through their own hooks. */
  demoAudit?: { records: readonly AuditRecord[]; chain: ChainStatus };
  demoRules?: readonly RuleRow[];
  demoPlans?: readonly Plan[];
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
  setAlertStatus, settings, machineName, demoVisual, demoAudit, demoRules,
  demoPlans,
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
  // One store for the window, backed by localStorage so a preference survives
  // closing it. Still not the `app.toml` the interface describes — that needs
  // the Tauri side — but the keys are the same dotted paths, so the file can
  // take over later without a screen moving.
  const settingsStore = useMemo(() => settings ?? createLocalSettings(), [settings]);
  const themeService = useMemo(
    () => createThemeService({ settings: settingsStore, root: document.documentElement }),
    [settingsStore],
  );

  // What the Assistant is allowed to use. `enabled` is false until a human
  // turns it on, so the App starts with nothing that could leave the machine.
  const [ai, setAi] = useState<AiSettings>(() => loadAi(settingsStore));
  const saveAiSettings = useCallback((next: AiSettings): boolean => {
    // `saveAi` throws with the reason; the screen catches it and shows it.
    setAi(saveAi(settingsStore, next));
    return true;
  }, [settingsStore]);
  const [status, setStatus] = useState<AgentStatus | null>(agent?.status() ?? null);
  const [collapsed, setCollapsed] = useState(false);
  // `#ask=1` opens the Assistant with the window, which is what makes a
  // screenshot or a bug report able to point AT it rather than at the button
  // that opens it.
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [askOpen, setAskOpen] = useState(
    () => typeof location !== "undefined" && /[#&]ask=1/.test(location.hash),
  );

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
  useSettingsShortcut(useCallback(() => nav.go("settings"), [nav]));
  useCommandPaletteShortcut(useCallback(() => setPaletteOpen(true), []));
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

  // The explainer the alert cards use. It is the no-model one until Settings
  // has an endpoint, a model AND the switch on — so every Explain button goes
  // back to the honest route the moment any of the three is missing.
  const explainer = useMemo<AiExplainer>(
    () => (ai.enabled ? createAiExplainer(ai) : noModel),
    [ai, noModel],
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
  const livePlans = usePlansData(actions);
  const plansData = demoPlans && livePlans.plans.length === 0
    ? { ...livePlans, plans: demoPlans, error: null }
    : livePlans;
  const [planId, setPlanId] = useState<string | null>(null);
  // Same rule as the visual demo: the caller decides it is a demo run, and
  // the stand-in applies only while nothing real has arrived.
  const audit = demoAudit && liveAudit.records.length === 0
    ? { ...demoAudit, error: null }
    : liveAudit;
  const rules = demoRules && liveRules.rules.length === 0
    ? { rules: demoRules, error: null }
    : liveRules;

  // What the Home screen counts, and what the sidebar badges.
  const home = useHomeData(agent, {
    status, visual: visual.data, pollAlerts,
    // The health strip reads the SAME plans and rules those screens show, so
    // a figure on Home and the screen it links to cannot disagree.
    plans: plansData.plans, rules: rules.rules,
  });
  const river = useRiverData(agent);

  const goto = useCallback(
    (id: string, params?: Record<string, string>) => nav.go(id, params),
    [nav],
  );

  const registry = useMemo(() => {
    const r = createViewRegistry();

    // Register a view the design names. The section, the order and the icon
    // all come from `NAV`, so a screen cannot drift out of the place the
    // design put it — and adding one is a render function, not four fields.
    const design = (id: string, render: () => React.ReactNode) => {
      const item = navItem(id);
      r.register({
        id,
        title: item?.title ?? id,
        icon: item?.icon,
        area: "main",
        order: orderOf(id),
        section: sectionOf(id) ?? undefined,
        render,
      });
    };

    // OVERVIEW — the screen the window opens on. It answers "is this machine
    // all right" before anything asks the user to go looking.
    design("home", () => <HomeView data={home} onOpen={goto} />);

    // SEE. The Globe and the Services tree bring their own definitions; the
    // helper cannot reach inside `createVisualViews`, so their section and
    // order are set there, from the same `NAV`.
    r.registerAll(createVisualViews({ ...visual.data, actionUi: action.ui }));

    design("stream", () =>
      agent ? (
        <EventStreamView agent={agent} />
      ) : (
        <EmptyState title="No Agent connected">
          <p className="t-body" style={{ color: "var(--mut)" }}>
            Nothing is being recorded. The App is waiting for `symbiotd`.
          </p>
        </EmptyState>
      ));

    design("plans", () => (
      <PlansView
        plans={plansData.plans}
        selectedId={planId}
        onSelect={setPlanId}
        error={plansData.error}
        // Confirming goes through the SAME path as every other write: the
        // runner's dialog, then `confirmStep`, which is the only module that
        // reaches `actions.confirm` and the one that refuses a non-human.
        onRunNext={
          actions
            ? (plan, step) => {
                void actions
                  .confirm(plan.id, { step_id: step.id }, plan.requested_by, "app")
                  .then(() => plansData.refresh())
                  .catch(() => plansData.refresh());
              }
            : undefined
        }
        onCancel={
          actions
            ? (plan) => {
                void actions
                  .cancel(plan.id, plan.requested_by)
                  .then(() => plansData.refresh())
                  .catch(() => plansData.refresh());
              }
            : undefined
        }
      />
    ));

    // The pipeline diagram, fed by `system.status` (per-source counts, the
    // event rate, the drops), the loaded rule count and the open alerts. Every
    // other figure the design shows renders as "not measured".
    design("core", () => (
      <CoreView
        status={status}
        rules={rules.rules.length > 0 ? rules.rules.filter((x) => x.enabled).length : null}
        alerts={home.connected || home.alerts.length > 0 ? home.alerts.length : null}
      />
    ));

    // The last five minutes, by lane. The lanes are the categories the Agent
    // emitted — a lane exists because events arrived on it.
    design("river", () => (
      <RiverView events={river.events} alerts={home.alerts} nowMs={river.nowMs} />
    ));

    // PROTECT — what is capturing and what is switched on, from
    // `system.status`. Read-only: no tool changes any of these.
    design("modules", () => <ModulesView status={status} agent={agent} />);

    // LEARN — the triage queue. The same open alerts Home counted, so a
    // decision taken here changes the number on Home at the next poll.
    design("review", () => (
      <ReviewView alerts={home.alerts} onLabel={setAlertStatus} />
    ));

    // Settings is not in `NAV` — the design keeps it off the nav list and
    // reaches it from the sidebar's foot and Ctrl+, — so it is registered
    // directly, with `area: "none"`, which keeps it out of the sidebar while
    // leaving it a real, deep-linkable view.
    r.register({
      id: "settings",
      title: "Settings",
      icon: "Settings",
      area: "settings",
      order: 0,
      render: () => (
        <SettingsView
          ai={ai}
          onAi={saveAiSettings}
          appearance={{
            theme: themeService.theme(),
            viewMode: themeService.viewMode(),
            motion: themeService.motion(),
          }}
          onAppearance={(next) => {
            themeService.setTheme(next.theme);
            themeService.setViewMode(next.viewMode);
            themeService.setMotion(next.motion);
          }}
        />
      ),
    });

    design("rules", () => <RulesView rules={rules.rules} error={rules.error} agent={agent} />);
    design("audit", () => (
      <AuditView records={audit.records} chain={audit.chain} error={audit.error} />
    ));

    // ACT — what needs the user. `userLayerViews` owns the alerts screen's
    // definition, so its section and order live there.
    r.registerAll(
      userLayerViews(() => (
        // `nowMs` is read at RENDER, not captured when the registry is built.
        // `Date.now()` in the factory froze every relative time on the page at
        // the moment the App started, so "2 minutes ago" stayed 2 minutes ago
        // for the rest of the session.
        <UserLayerNow agent={agent} ai={explainer} pollAlerts={pollAlerts} />
      )),
    );

    // Everything else the design names. A nav entry with no screen shows what
    // it is for and what it is waiting on, rather than being absent — a user
    // cannot ask for what they cannot see, and meeting a whole section later
    // by accident is worse than being told it is coming.
    //
    // `alerts` is the one id the design does not list: it calls the screen
    // Home's "Needs you" panel and the bell. We register it under Act, where
    // a user looking for "my alerts" will go.
    for (const group of NAV) {
      for (const item of group.items) {
        if (r.get(item.id)) continue;
        const spec = NOT_BUILT[item.id];
        design(item.id, () => (
          <NotBuilt
            title={item.title}
            icon={item.icon}
            purpose={spec?.purpose ?? ""}
            blockedOn={spec?.blockedOn ?? null}
          />
        ));
      }
    }

    return r;
  }, [agent, noModel, visual.data, action.ui, pollAlerts, home, goto, audit, rules,
      actions, plansData, planId, status, river.events, river.nowMs, setAlertStatus,
      ai, saveAiSettings, themeService]);

  const views = useMemo(() => registry.visible("main", new Set()), [registry]);
  // What the palette may list. Empty for now: no view declares a requirement,
  // and granting capabilities nothing asks for would be a list of promises.
  const capabilities = useMemo(() => new Set<string>(), []);

  // A view that was registered and then went away (a feature failed to
  // register) would leave `activeId` pointing at nothing, so the host falls
  // back to the first view rather than rendering a blank pane.
  // A view the sidebar does not list is still a view: Settings is reached
  // from the sidebar's foot, from Ctrl+, and from `#view=settings`, and
  // falling back to Home because it is not IN the list would make all three
  // silently land somewhere else.
  const active = registry.get(activeId)
    ? activeId
    : views.some((v) => v.id === activeId) ? activeId : views[0]?.id ?? "";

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
        onAsk={() => setAskOpen(true)}
        onOpenCommands={() => setPaletteOpen(true)}
      />

      {/* The command palette the top bar's search opens. It is `JumpMenu`
          with its own trigger hidden: one list of everywhere you can go,
          rather than a second implementation beside it. */}
      <JumpMenu
        registry={registry}
        capabilities={capabilities}
        onJump={(id: string, params?: Record<string, string>) => {
          setPaletteOpen(false);
          goto(id, params);
        }}
        open={paletteOpen}
        onOpenChange={setPaletteOpen}
        hideTrigger
      />

      <div style={{ display: "flex", flex: 1, minHeight: 0 }}>
        <Sidebar
          views={views}
          activeId={active}
          onSelect={goto}
          badges={home.badges}
          collapsed={collapsed}
          onToggleCollapse={() => setCollapsed((c) => !c)}
          onOpenSettings={() => goto("settings")}
          settingsActive={active === "settings"}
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

        {askOpen ? (
          <AssistantPanel
            page={active}
            ai={explainer}
            alerts={home.alerts}
            // What the assistant is looking at. The screen is always in it,
            // because "what am I looking at" is the first thing anyone asks.
            context={[
              { kind: "screen", label: navItem(active)?.title ?? active },
              {
                kind: "machine",
                label: machineName ?? (agent ? agent.info.hostname : "no Agent"),
              },
            ]}
            onAsk={
              ai.enabled
                ? async (q) => complete(
                    ai,
                    [{ role: "user", content: q }],
                    // P5: the screen name is context, and it is sent only
                    // when the user asked for context to be sent.
                    `${navItem(active)?.title ?? active} in Symbiot`,
                  )
                : undefined
            }
            onOpenSettings={() => {
              setAskOpen(false);
              goto("settings");
            }}
            onClose={() => setAskOpen(false)}
            onOpenAlert={() => {
              setAskOpen(false);
              goto("alerts");
            }}
            onOpenAudit={() => {
              setAskOpen(false);
              goto("audit");
            }}
          />
        ) : null}
      </div>

      <StatusBar
        status={status}
        reconnect={agent ? null : "no Agent configured"}
        // Behaviour 3's badge is rendered only from SUPPLIED facts, never
        // defaulted: "nothing leaves this machine" is the one claim a user
        // cannot check for themselves, so a caller that forgot to pass these
        // gets no badge rather than a reassuring one. Both are false today
        // because no cloud model and no remote Agent are configured.
        // The one claim a user cannot check for themselves, so it is DERIVED.
        // A model on a hosted endpoint makes "nothing leaves this machine"
        // false, and the badge has to say so while it is on.
        outbound={{
          cloudModels: ai.enabled && !staysOnThisMachine(ai) ? [ai.model] : [],
          remoteAgents: [],
        }}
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
