// `01-frontend/03-user-layer/event-stream-view`, behaviours 1, 2, 4 and 5.
// (3 filter chips and 6 the details panel are later in the increment order.)

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Button, Pill } from "../../ui/components";
import type { AgentClient, SymbiotEvent } from "../../contracts/types";
import {
  createBuffer, newCount, pause, receive, resume, type StreamBufferState,
} from "./buffer";

export interface EventStreamViewProps {
  agent: AgentClient;
  /** `ui.event_rate_sec` — seconds between visually added rows (behaviour 1). */
  eventRateSec?: number;
  /** "<n> EVENTS TODAY" for the header (behaviour 2). */
  eventsToday?: number;
}

function summarize(e: SymbiotEvent): string {
  const c = e.event.category;
  if (c === "network" && e.destination?.ip) {
    return `${e.network?.transport ?? "tcp"} → ${e.destination.ip}:${e.destination.port ?? ""}`;
  }
  if (c === "dns" && e.dns?.question?.name) return `resolved ${e.dns.question.name}`;
  if (c === "package" && e.package?.name) return `installed ${e.package.name}`;
  if (c === "process") {
    return e.event.type === "end"
      ? `exited (${e.process?.exit_code ?? 0})`
      : (e.process?.args ?? []).join(" ") || (e.process?.executable ?? "started");
  }
  return e.event.action;
}

export function EventStreamView({
  agent, eventRateSec = 1, eventsToday,
}: EventStreamViewProps) {
  const [buf, setBuf] = useState<StreamBufferState>(() => createBuffer());
  const [showTable, setShowTable] = useState(false);
  const [tick, setTick] = useState(0);
  const firstAt = useRef<number>(Date.now());

  useEffect(() => {
    const stop = agent.subscribe("events", null, (items, dropped) => {
      setBuf((s) => receive(s, items as SymbiotEvent[], dropped));
    });
    return stop;
  }, [agent]);

  // Behaviour 1's pacing clock. Only the paced list uses it; the table shows
  // everything, so it must not be gated on this.
  useEffect(() => {
    const id = setInterval(() => setTick((t) => t + 1), eventRateSec * 1000);
    return () => clearInterval(id);
  }, [eventRateSec]);

  const paced = useMemo(() => {
    if (showTable) return buf.visible;
    const allowance = Math.max(1, tick + 1);
    void firstAt;
    return buf.visible.slice(0, allowance);
  }, [buf.visible, showTable, tick]);

  const onPauseToggle = useCallback(() => {
    setBuf((s) => (s.paused ? resume(s) : pause(s)));
  }, []);

  const held = newCount(buf);

  return (
    <section style={{ display: "grid", gap: "var(--sp-3)", padding: "var(--sp-4)" }}>
      <header style={{ display: "flex", alignItems: "center", gap: "var(--sp-3)" }}>
        {/* Behaviour 2: the header text is specified verbatim. */}
        <h2 className="t-label" style={{ color: "var(--ink)", margin: 0 }}>
          EVENT STREAM — CAPTURED TO SQLITE (REDACTED FIRST)
        </h2>
        <span className="t-meta" data-testid="events-today" style={{ color: "var(--mut)" }}>
          {eventsToday ?? buf.visible.length} EVENTS TODAY
        </span>
        <span style={{ flex: 1 }} />
        <Button onClick={() => setShowTable((v) => !v)}>
          {showTable ? "LIVE VIEW" : "TABLE VIEW"}
        </Button>
        <Button onClick={onPauseToggle} tone={buf.paused ? "warn" : "ok"}>
          {buf.paused ? "RESUME" : "PAUSE"}
        </Button>
      </header>

      {/* Behaviour 4: the "<n> new" button while paused. */}
      {buf.paused ? (
        <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-3)" }}>
          <Pill tone="warn">PAUSED</Pill>
          <Button variant="filled" tone="warn" onClick={onPauseToggle}>
            {held} new
          </Button>
          {buf.overflowed > 0 ? (
            <span className="t-meta" data-testid="overflowed" style={{ color: "var(--warn)" }}>
              buffer full — {buf.overflowed} oldest held events discarded
            </span>
          ) : null}
        </div>
      ) : null}

      {/* Behaviour 5: dropped counts from the subscription. */}
      {buf.droppedBySubscription > 0 ? (
        <div className="t-meta" data-testid="skipped" style={{ color: "var(--warn)" }}>
          {buf.droppedBySubscription} events skipped for display
        </div>
      ) : null}

      <ol
        data-testid="stream"
        aria-label="Event stream"
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: 1 }}
      >
        {paced.map((e) => (
          <li
            key={e.event.id}
            data-testid="row"
            style={{
              display: "grid",
              gridTemplateColumns: "92px 110px 140px 1fr",
              gap: "var(--sp-3)",
              padding: "var(--sp-2) var(--sp-3)",
              background: "var(--srf)",
              borderRadius: "var(--r-sm)",
            }}
          >
            {/* Behaviour 1: time, type, process, summary. */}
            <span className="t-meta" style={{ color: "var(--dim)" }}>
              {e["@timestamp"].slice(11, 19)}
            </span>
            <span className="t-label" style={{ color: "var(--mut)" }}>
              {e.event.category}
            </span>
            <span className="t-code" style={{ color: "var(--ink)" }}>
              {e.process?.name ?? e.event.module}
            </span>
            <span className="t-body" style={{ color: "var(--mut)" }}>
              {summarize(e)}
            </span>
          </li>
        ))}
      </ol>
    </section>
  );
}
