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
import { createVisualViews, EMPTY_VISUAL_DATA } from "./features/visual/views";
import type { AiChunk, AiExplainer } from "./features/user-layer/types";
import { Tabs, ViewHost } from "./shell/Tabs";
import { StatusBar } from "./features/status-bar/StatusBar";
import { EventStreamView } from "./features/event-stream/EventStreamView";
import { EmptyState } from "./ui/components";
import type { AgentClient, AgentStatus } from "./contracts/types";

export interface AppProps {
  agent: AgentClient | null;
  windowApi?: WindowApi;
  closeToTray?: boolean;
}

export function App({ agent, windowApi, closeToTray = false }: AppProps) {
  const api = useMemo(() => windowApi ?? createFakeWindowApi(), [windowApi]);
  const [status, setStatus] = useState<AgentStatus | null>(agent?.status() ?? null);
  const [activeId, setActiveId] = useState("stream");
  const [proposed, setProposed] = useState<string | null>(null);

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
        <UserLayerView agent={agent} nowMs={Date.now()} ai={noModel} />
      )),
    );

    // 09-visual-views. EMPTY_VISUAL_DATA on purpose: the channels these read
    // (`destinations.list`, `geo.status`, `network.process_rollup`,
    // `system_map.get_process_tree`) do not exist in the Agent yet, so each
    // view shows its own empty state. Feeding them a fake would teach the
    // screens to depend on a shape nobody has agreed, and would show a user
    // traffic that is not happening.
    r.registerAll(createVisualViews(EMPTY_VISUAL_DATA));

    return r;
  }, [agent, noModel]);

  const views = useMemo(() => registry.visible("main", new Set()), [registry]);

  return (
    <div style={{ display: "grid", gridTemplateRows: "auto 1fr auto", height: "100vh" }}>
      <ResizeBorders api={api} />
      <TitleBar
        api={api}
        closeToTray={closeToTray}
        tabsSlot={<Tabs views={views} activeId={activeId} onSelect={setActiveId} />}
      />
      <main style={{ overflow: "auto", background: "var(--bg)" }}>
        <ViewHost registry={registry} activeId={activeId} onSelect={setActiveId} />
        {proposed ? (
          // Step 1 has no ActionUI yet, so a proposal is SHOWN rather than
          // silently dropped. The App never performs the write itself.
          <p className="t-meta" data-testid="proposal"
             style={{ color: "var(--warn)", padding: "0 var(--sp-4)" }}>
            proposed: {proposed} — confirmation UI arrives with the action layer
          </p>
        ) : null}
      </main>
      <StatusBar
        status={status}
        reconnect={agent ? null : "no Agent configured"}
        onProposeCapture={agent ? (next) => setProposed(`capture.${next}`) : undefined}
      />
    </div>
  );
}
