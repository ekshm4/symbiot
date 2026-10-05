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
    return r;
  }, [agent]);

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
