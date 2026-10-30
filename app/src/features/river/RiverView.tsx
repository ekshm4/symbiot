// The River screen.
//
// Lanes down the left, five minutes of events across. Each dot is one event at
// the time it happened; a diamond is an event an alert cites as evidence.
//
// The design animates its dots along the lane. These do not move on their own:
// they move because time does, once a second, and a dot's position is its
// timestamp. Motion that means nothing would be the one thing on this screen a
// user could not check.

import { useMemo, useState } from "react";
import { Page, PageHeader } from "../../ui/page";
import { EmptyState } from "../../ui/components";
import { riverModel, rateLabel, WINDOW_MS } from "./lanes";
import type { RiverLane } from "./lanes";
import type { SymbiotEvent } from "../../contracts/types";
import type { Alert } from "../user-layer/types";

export interface RiverViewProps {
  events: readonly SymbiotEvent[];
  alerts: readonly Alert[];
  nowMs: number;
  windowMs?: number;
}

const LANE_H = 80;
const LEFT = 160;
const RIGHT = 980;
const WIDTH = 1000;

function riskTone(risk: string): string {
  return risk === "ACT NOW" ? "var(--hot)" : risk === "WATCH" ? "var(--warn)" : "var(--info)";
}

export function RiverView({ events, alerts, nowMs, windowMs = WINDOW_MS }: RiverViewProps) {
  const model = useMemo(
    () => riverModel(events, alerts, nowMs, windowMs),
    [events, alerts, nowMs, windowMs],
  );
  const [selected, setSelected] = useState<string | null>(null);
  const open: RiverLane | null =
    model.lanes.find((l) => l.id === selected) ?? model.lanes[0] ?? null;

  const minutes = Math.round(windowMs / 60_000);

  return (
    <Page testId="river-view">
      <PageHeader
        title="River"
        description={`Every event of the last ${minutes} minutes, by where it came from.`}
      />

      {model.lanes.length === 0 ? (
        <EmptyState title="Nothing in the last few minutes">
          <p className="t-body" style={{ color: "var(--mut)" }}>
            {/* An empty river is a fact about the machine OR about the
                connection, and the two read identically as a blank canvas. */}
            No events have arrived. If the Agent is connected and capturing,
            this machine has simply been quiet.
          </p>
        </EmptyState>
      ) : (
        <>
          <div
            className="card"
            data-testid="river-canvas"
            style={{ padding: 0, overflow: "auto" }}
          >
            <svg
              viewBox={`0 0 ${WIDTH} ${model.lanes.length * LANE_H + 30}`}
              width="100%"
              role="img"
              aria-label={`${model.lanes.length} lanes. Each lane's figures are listed below.`}
              style={{ display: "block" }}
            >
              {model.lanes.map((lane, i) => {
                const y = 40 + i * LANE_H;
                const on = lane.id === open?.id;
                return (
                  <g
                    key={lane.id}
                    data-testid={`river-lane-${lane.id}`}
                    onClick={() => setSelected(lane.id)}
                    style={{ cursor: "pointer" }}
                  >
                    <rect
                      x={0} y={y - LANE_H / 2 + 4} width={WIDTH} height={LANE_H - 8} rx={10}
                      fill={on ? "var(--brand-tint)" : "transparent"}
                      stroke={on ? "var(--ln)" : "none"}
                    />
                    <text x={16} y={y - 6} fill="var(--ink)"
                          style={{ font: "600 13px var(--font-ui)" }}>
                      {lane.label}
                    </text>
                    <text x={16} y={y + 12} fill="var(--mut)"
                          style={{ font: "500 11px var(--font-mono)" }}>
                      {rateLabel(lane.perMin)}
                    </text>
                    <line x1={LEFT} y1={y} x2={RIGHT} y2={y} stroke="var(--ln)" strokeWidth={1} />

                    {lane.dots.map((d) => {
                      const x = LEFT + d.at * (RIGHT - LEFT);
                      // A deterministic wobble off the line, so a burst reads
                      // as several events rather than one fat dot. From the
                      // id, so it does not jitter on every re-render.
                      const dy = ((d.id.charCodeAt(d.id.length - 1) % 3) - 1) * 6;
                      if (!d.alert) {
                        return (
                          <circle key={d.id} cx={x} cy={y + dy} r={3}
                                  fill="var(--mut)" opacity={0.85} />
                        );
                      }
                      const col = riskTone(d.alert.risk);
                      return (
                        <g key={d.id} data-testid={`river-pin-${d.id}`}>
                          <rect
                            x={x - 6} y={y - 6} width={12} height={12}
                            transform={`rotate(45 ${x} ${y})`}
                            fill={col} stroke="var(--bg)" strokeWidth={2}
                          />
                          <title>{d.alert.label}</title>
                        </g>
                      );
                    })}
                  </g>
                );
              })}
              <text x={LEFT} y={model.lanes.length * LANE_H + 20} fill="var(--dim)"
                    style={{ font: "400 10px var(--font-mono)" }}>
                {minutes} min ago
              </text>
              <text x={RIGHT} y={model.lanes.length * LANE_H + 20} textAnchor="end"
                    fill="var(--dim)" style={{ font: "400 10px var(--font-mono)" }}>
                now
              </text>
            </svg>
          </div>

          {model.unpinned > 0 ? (
            <p className="t-meta" data-testid="river-unpinned"
               style={{ margin: "var(--sp-2) 0 0", color: "var(--dim)" }}>
              {model.unpinned === 1
                ? "1 open alert is not marked here: the event it cites is older than this window."
                : `${model.unpinned} open alerts are not marked here: the events they cite are older than this window.`}
            </p>
          ) : null}

          <h2 className="t-label" style={{ margin: "var(--sp-5) 0 var(--sp-2)", color: "var(--dim)" }}>
            EVERY LANE
          </h2>
          <ul
            data-testid="river-list"
            style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
          >
            {model.lanes.map((lane) => (
              <li
                key={lane.id}
                className="card"
                data-testid={`river-row-${lane.id}`}
                style={{ display: "grid", gap: "var(--sp-1)", padding: "var(--sp-3)" }}
              >
                <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "baseline", flexWrap: "wrap" }}>
                  <strong className="t-body" style={{ color: "var(--ink)" }}>{lane.label}</strong>
                  <span className="t-meta" style={{ color: "var(--mut)" }}>
                    {lane.count} in {minutes} min · {rateLabel(lane.perMin)}
                  </span>
                </div>
                {lane.latest ? (
                  <code className="t-code" style={{ color: "var(--dim)" }}>{lane.latest}</code>
                ) : null}
              </li>
            ))}
          </ul>
        </>
      )}
    </Page>
  );
}
