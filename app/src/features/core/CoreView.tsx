// The Core screen: the pipeline diagram.
//
// The graph is the design's. What it is fed is this Agent: see `pipeline.ts`
// for why the model stage is drawn dead rather than drawn.
//
// As on Services, the SVG is followed by the same nodes as a list — an SVG
// cannot be tabbed through or read out, and this screen is the one that
// answers "where does my data go", which is not a question to answer only in
// pictures.

import { useMemo, useState } from "react";
import { Page, PageHeader, StatRow } from "../../ui/page";
import { coreModel, coreStats } from "./pipeline";
import type { CoreInputs, CoreNode } from "./pipeline";

const NODE_W = 180;
const NODE_H = 48;
const CORE_W = 196;
const CORE_H = 64;
const VIEW_W = 1040;
const VIEW_H = 580;

function tone(h: CoreNode["health"]): string {
  return h === "hot" ? "var(--hot)"
    : h === "warn" ? "var(--warn)"
      : h === "off" ? "var(--dim)" : "var(--ok)";
}

function box(n: CoreNode): { w: number; h: number } {
  return n.kind === "core" ? { w: CORE_W, h: CORE_H } : { w: NODE_W, h: NODE_H };
}

/** The design's bezier between two stages, from node centre to node centre. */
export function edgePath(a: CoreNode, b: CoreNode): string {
  const dx = (b.x - a.x) / 2;
  return `M${a.x} ${a.y} C${a.x + dx} ${a.y} ${b.x - dx} ${b.y} ${b.x} ${b.y}`;
}

export function CoreView(inputs: CoreInputs) {
  const { nodes, edges } = useMemo(() => coreModel(inputs), [inputs]);
  const stats = useMemo(() => coreStats(inputs), [inputs]);
  const pipeline = inputs.status?.pipeline;
  const counts = pipeline?.counts;
  const lostByCategory = pipeline?.queue_dropped_by_category;
  const lossDetails = lostByCategory && Object.entries(lostByCategory)
    .filter(([, count]) => count > 0).map(([category, count]) => `${category}: ${count.toLocaleString()}`);
  const known = (value: number | undefined) => value === undefined ? "unknown" : value.toLocaleString();
  const [selected, setSelected] = useState<string | null>(null);
  const byId = useMemo(
    () => Object.fromEntries(nodes.map((n) => [n.id, n])) as Record<string, CoreNode>,
    [nodes],
  );
  const open = selected ? byId[selected] : null;

  return (
    <Page testId="core-view">
      <PageHeader
        title="Core"
        description="Everything this machine records, and every stage it passes through."
        aside={<StatRow stats={stats} />}
      />

      <section className="card" aria-label="Event queue evidence" data-testid="core-queue-evidence"
        style={{ marginBottom: "var(--sp-3)", padding: "var(--sp-3)" }}>
        <strong className="t-body">What happened to incoming events</strong>
        <p className="t-meta" style={{ margin: "var(--sp-1) 0 0", color: "var(--mut)" }}>
          Since this Agent started: {known(counts?.queue_admitted)} entered the queue · {known(counts?.queue_dropped)} lost in the queue · {known(pipeline?.queue_depth)} waiting now.
        </p>
        <p className="t-meta" style={{ margin: "var(--sp-1) 0 0", color: "var(--mut)" }}>
          {known(counts?.rejected)} rejected during normalization · {known(counts?.persisted)} saved locally · {known(counts?.subscriber_offers)} offered to connected views. Offers are not confirmed deliveries.
        </p>
        <p className="t-meta" style={{ margin: "var(--sp-1) 0 0", color: "var(--mut)" }}>
          Queue loss by event category: {lossDetails ? (lossDetails.length ? lossDetails.join(" · ") : "none recorded") : "unavailable on this Agent"}. Source rate-limit drops shown in the diagram are counted separately.
        </p>
      </section>

      <div
        className="card"
        data-testid="core-canvas"
        style={{
          padding: 0, overflow: "auto", maxHeight: "38rem",
          backgroundImage: "radial-gradient(var(--canvas-dot) 1px, transparent 1px)",
          backgroundSize: "16px 16px",
        }}
      >
        <svg
          viewBox={`0 0 ${VIEW_W} ${VIEW_H}`}
          width={VIEW_W}
          height={VIEW_H}
          role="img"
          aria-label="The event pipeline. Every stage is listed below the diagram."
          style={{ display: "block", maxWidth: "100%" }}
        >
          {edges.map((e) => {
            const a = byId[e.from];
            const b = byId[e.to];
            if (!a || !b) return null;
            return (
              <path
                key={`${e.from}>${e.to}`}
                d={edgePath(a, b)}
                fill="none"
                stroke={e.off ? "var(--ln)" : "var(--mut)"}
                strokeWidth={e.off ? 1 : 1.25}
                strokeDasharray={e.off ? "4 5" : undefined}
                opacity={e.off ? 0.6 : 0.8}
              />
            );
          })}

          {nodes.map((n) => {
            const { w, h } = box(n);
            const t = tone(n.health);
            return (
              <g
                key={n.id}
                data-testid={`core-node-${n.id}`}
                onClick={() => setSelected(n.id === selected ? null : n.id)}
                style={{ cursor: "pointer" }}
              >
                <rect
                  x={n.x - w / 2} y={n.y - h / 2} width={w} height={h}
                  rx={n.kind === "core" ? 12 : h / 2}
                  fill={n.kind === "core" ? "var(--raised)" : "var(--srf)"}
                  stroke={n.id === selected ? "var(--brand)" : n.health === "off" ? "var(--ln)" : t}
                  strokeWidth={n.id === selected || n.kind === "core" ? 1.5 : 1}
                  opacity={n.health === "off" ? 0.6 : 1}
                />
                <circle cx={n.x - w / 2 + 14} cy={n.y} r={3.5} fill={t} />
                <text
                  x={n.x - w / 2 + 26} y={n.y - 2}
                  fill="var(--ink)"
                  style={{ font: "500 11px var(--font-ui)", letterSpacing: ".04em" }}
                >
                  {n.label}
                </text>
                <text
                  x={n.x - w / 2 + 26} y={n.y + 13}
                  fill={n.count === null ? "var(--dim)" : "var(--mut)"}
                  style={{ font: "400 10px var(--font-mono)" }}
                >
                  {n.count ?? "not measured"}
                </text>
              </g>
            );
          })}
        </svg>
      </div>

      {open ? (
        <div
          className="card"
          data-testid="core-detail"
          style={{ marginTop: "var(--sp-3)", display: "grid", gap: "var(--sp-2)" }}
        >
          <strong className="t-body" style={{ color: "var(--ink)" }}>{open.label}</strong>
          <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{open.what}</p>
          <code className="t-code" style={{ color: "var(--dim)" }}>{open.technical}</code>
        </div>
      ) : null}

      <h2 className="t-label" style={{ margin: "var(--sp-5) 0 var(--sp-2)", color: "var(--dim)" }}>
        EVERY STAGE
      </h2>
      <ul
        data-testid="core-list"
        style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: "var(--sp-2)" }}
      >
        {nodes.map((n) => (
          <li
            key={n.id}
            className="card"
            data-testid={`core-row-${n.id}`}
            style={{ display: "grid", gap: "var(--sp-1)", padding: "var(--sp-3)" }}
          >
            <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-2)", flexWrap: "wrap" }}>
              <span
                aria-hidden="true"
                style={{
                  width: 8, height: 8, borderRadius: "var(--r-round)",
                  background: tone(n.health), flex: "none",
                }}
              />
              <strong className="t-body" style={{ color: "var(--ink)" }}>{n.label}</strong>
              <span
                className="t-meta"
                style={{ color: n.count === null ? "var(--dim)" : "var(--mut)" }}
              >
                {n.count ?? "not measured"}
              </span>
            </div>
            <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{n.what}</p>
            <code className="t-code" style={{ color: "var(--dim)" }}>{n.technical}</code>
          </li>
        ))}
      </ul>
    </Page>
  );
}
