// The increment 0 shell: title bar, one main tab, the event stream and the
// status bar, composed from the six step-1 specs.
//
// It runs against the TESTKIT fake by default, so `npm run dev` works with no
// Agent and no mock-agent process. Step 2 replaces the fake with the real
// `agent-client` at the same boundary; nothing in these screens changes.

import { useEffect, useMemo, useState } from "react";
import { TitleBar, ResizeBorders } from "./shell/TitleBar";
import { createFakeWindowApi, type WindowApi } from "./shell/windowApi";
import { createViewRegistry } from "./shell/views";
import { UserLayerView, userLayerViews } from "./features/user-layer";
import type { Alert } from "./features/user-layer/types";
import { createVisualViews } from "./features/visual/views";
import { useVisualData } from "./features/visual/useVisualData";
import { useActionRunner } from "./features/actions/ActionRunner";
import type { AiChunk, AiExplainer } from "./features/user-layer/types";
import { Tabs, ViewHost } from "./shell/Tabs";
import { StatusBar } from "./features/status-bar/StatusBar";
import { EventStreamView } from "./features/event-stream/EventStreamView";
import { EmptyState } from "./ui/components";
import type { AgentClient, AgentStatus } from "./contracts/types";
import type { ActionsAgent } from "./features/actions/types";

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
}: AppProps) {
  const api = useMemo(() => windowApi ?? createFakeWindowApi(), [windowApi]);
  const [status, setStatus] = useState<AgentStatus | null>(agent?.status() ?? null);
  const [activeId, setActiveId] = useState("stream");
  // Removed with the proposal line below: the status bar's pause now goes
  // through the real confirm flow, so there is nothing to hold.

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
  const visual = useVisualData(agent);

  // The other end of `ActionUi`: proposal -> plan -> confirm dialog ->
  // outcome. With no `actions` client the runner still mounts and reports
  // that nothing is connected when a button is pressed, which is the honest
  // failure — a user learns why instead of watching a click do nothing.
  const action = useActionRunner(actions);

  const registry = useMemo(() => {
    const r = createViewRegistry();
    r.register({
      id: "stream", title: "STREAM", area: "main", order: 1,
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

    // 03-user-layer. ALERTS is order 2, after STREAM.
    r.registerAll(
      userLayerViews(() => (
        // `nowMs` is read at RENDER, not captured when the registry is built.
        // `Date.now()` in the factory froze every relative time on the page at
        // the moment the App started, so "2 minutes ago" stayed 2 minutes ago
        // for the rest of the session.
        <UserLayerNow agent={agent} ai={noModel} pollAlerts={pollAlerts} />
      )),
    );

    // 09-visual-views, now reading the REAL Agent. `destinations.list` and
    // `network.process_rollup` are served, so the Globe shows this machine's
    // own traffic. It used to mount EMPTY_VISUAL_DATA with a comment saying
    // those channels did not exist yet — they did by the time anyone looked,
    // and the result was an empty map on a machine plainly using the network.
    //
    // `system_map.get_process_tree` and `geo.status` still do not exist, so
    // the tree stays empty and the Globe keeps its honest "no GeoIP database"
    // banner. A fake would teach the screens a shape nobody agreed.
    r.registerAll(createVisualViews({ ...visual.data, actionUi: action.ui }));

    return r;
  }, [agent, noModel, visual.data, action.ui, pollAlerts]);

  const views = useMemo(() => registry.visible("main", new Set()), [registry]);

  return (
    // The chrome FLOATS over the content (apple-design §12) instead of each
    // bar owning a grid row. `main` fills the window and is padded by the two
    // bar heights, so the first and last rows are never hidden, but scrolled
    // content passes under the translucent bars rather than stopping at them.
    <div style={{ position: "relative", height: "100vh", overflow: "hidden" }}>
      <ResizeBorders api={api} />
      <TitleBar
        api={api}
        closeToTray={closeToTray}
        tabsSlot={<Tabs views={views} activeId={activeId} onSelect={setActiveId} />}
      />
      <main
        style={{
          position: "absolute",
          inset: 0,
          overflow: "auto",
          paddingTop: "var(--titlebar-h)",
          paddingBottom: "var(--statusbar-h)",
          background: "var(--bg)",
        }}
      >
        <ViewHost registry={registry} activeId={activeId} onSelect={setActiveId} />
        {/* The confirm dialog, the denial and the outcome all land here:
            inside `main`, so they sit with the screen that proposed. */}
        {action.overlay}
      </main>
      <StatusBar
        status={status}
        reconnect={agent ? null : "no Agent configured"}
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
