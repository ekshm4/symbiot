// `01-frontend/03-user-layer/event-stream-view`, behaviours 1-6.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Button, Chip, Pill } from "../../ui/components";
import { PageHeader } from "../../ui/page";
import type { AgentClient, SymbiotEvent } from "../../contracts/types";
import {
  createBuffer, newCount, pause, receive, resume, type StreamBufferState,
} from "./buffer";
import { FILTER_CHIPS, toConditions } from "./filters";

export interface EventStreamViewProps {
  agent: AgentClient;
  /** `ui.event_rate_sec` — seconds between visually added rows (behaviour 1). */
  eventRateSec?: number;
  /** "<n> EVENTS TODAY" for the header (behaviour 2). */
  eventsToday?: number;
  /**
   * Behaviour 6: "clicking a row opens the details panel". The view emits the
   * intent; the panel is shared and opened by whoever owns it (the details-view
   * tech spec's `open-details` command). Absent means the rows are plain text
   * rather than dead buttons.
   */
  onOpenDetails?: (event: SymbiotEvent) => void;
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
  agent, eventRateSec = 1, eventsToday, onOpenDetails,
}: EventStreamViewProps) {
  const [buf, setBuf] = useState<StreamBufferState>(() => createBuffer());
  const [showTable, setShowTable] = useState(false);
  const [tick, setTick] = useState(0);
  const firstAt = useRef<number>(Date.now());

  // Behaviour 3: the chips and the search box ARE the subscription's filter.
  // Filtering the buffer client-side instead would make "<n> EVENTS TODAY" and
  // the dropped count describe a different stream from the one on screen.
  const [selectedChips, setSelectedChips] = useState<readonly string[]>([]);
  const [search, setSearch] = useState("");
  const where = useMemo(() => toConditions(selectedChips, search), [selectedChips, search]);
  const whereKey = JSON.stringify(where);

  useEffect(() => {
    // Changing the filter re-subscribes, and the rows already on screen no
    // longer match it — so the buffer is cleared rather than left showing
    // events the new filter excludes.
    setBuf((s) => createBuffer(s.visibleMax));
    const stop = agent.subscribe("events", where, (items, dropped) => {
      setBuf((s) => receive(s, items as SymbiotEvent[], dropped));
    });
    return stop;
    // `where` is rebuilt on every render; its CONTENT is what must trigger a
    // re-subscribe, or every render would tear the subscription down.
  }, [agent, whereKey]);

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
    <section style={{ display: "grid", gap: "var(--sp-3)", padding: "var(--sp-6)", maxWidth: "84rem" }}>
      {/* The design's page header. The line below it is behaviour 2's,
          specified verbatim, so it stays — as the strip over the table it
          describes rather than as the page's title. */}
      <PageHeader
        title="Event stream"
        description="Everything Symbiot captured, newest first. Secrets are masked before anything is written."
      />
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

      {/* Behaviour 3: the chips and the search box. */}
      <div
        data-testid="filters"
        style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}
      >
        {FILTER_CHIPS.map((chip) => (
          <Chip
            key={chip.id}
            selected={selectedChips.includes(chip.id)}
            onToggle={() =>
              setSelectedChips((s) =>
                s.includes(chip.id) ? s.filter((id) => id !== chip.id) : [...s, chip.id],
              )
            }
          >
            {chip.label}
          </Chip>
        ))}
        <input
          type="search"
          data-testid="stream-search"
          aria-label="Search events"
          placeholder="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          className="t-code"
          style={{
            minHeight: "var(--hit-min)",
            padding: "0 var(--sp-3)",
            borderRadius: "var(--r-sm)",
            border: "1px solid var(--ln)",
            background: "transparent",
            color: "var(--ink)",
          }}
        />
      </div>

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
        {paced.map((e) => {
          // Behaviour 6. A clickable row must be a real <button> so it is
          // Tab-reachable and gets the focus ring; a div with onClick would
          // make the details view unreachable without a mouse.
          const Cells = (
            <>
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
            </>
          );
          const layout = {
            display: "grid",
            gridTemplateColumns: "92px 110px 140px 1fr",
            gap: "var(--sp-3)",
            padding: "var(--sp-2) var(--sp-3)",
            background: "var(--srf)",
            borderRadius: "var(--r-sm)",
            textAlign: "left" as const,
            width: "100%",
          };
          return (
            <li key={e.event.id}>
              {onOpenDetails !== undefined ? (
                <button
                  type="button"
                  data-testid="row"
                  data-event-id={e.event.id}
                  onClick={() => onOpenDetails(e)}
                  style={{ ...layout, border: "1px solid transparent", cursor: "pointer" }}
                >
                  {Cells}
                </button>
              ) : (
                <div data-testid="row" data-event-id={e.event.id} style={layout}>
                  {Cells}
                </div>
              )}
            </li>
          );
        })}
      </ol>
    </section>
  );
}
