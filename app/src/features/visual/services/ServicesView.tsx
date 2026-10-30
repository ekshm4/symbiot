// The Services tree screen — the design's canvas.
//
// Ported from `design/prototype.js`: the title, the one-line description, the
// stat row, "Reset layout", and the canvas of process boxes joined
// parent → child with elbow connectors.
//
// The existing `ServicesTree` list is kept and rendered BELOW the canvas, and
// that is not a compromise. An SVG canvas cannot be tabbed through or read
// out; the list is the same processes in a form a keyboard and a screen
// reader can use, and it carries this section's spec'd behaviours (the
// sub-description, the pid and CPU, the refresh that keeps expansion state,
// the network sub-line). Drawing only the canvas would have made the screen
// prettier and unusable for some people.

import { useMemo, useState } from "react";
import { Page, PageHeader, StatRow } from "../../../ui/page";
import { Icon } from "../../../ui/icons";
import { ServicesTree } from "./ServicesTree";
import { NODE_H, NODE_W, counts, edgePath, layout } from "./tree";
import type { ProcessNode } from "../types";

export interface ServicesViewProps {
  tree: readonly ProcessNode[];
}

export function ServicesView({ tree }: ServicesViewProps) {
  const [zoom, setZoom] = useState(1);
  const laid = useMemo(() => layout(tree), [tree]);
  const stat = useMemo(() => counts(tree), [tree]);

  return (
    <Page testId="services-view">
      <PageHeader
        title="Services tree"
        description="Every running process and what started it."
        aside={
          <div style={{ display: "flex", alignItems: "center", gap: "var(--sp-5)" }}>
            <StatRow
              stats={[
                { value: stat.processes, label: "processes" },
                { value: stat.networked, label: "on the network" },
                {
                  value: stat.watch,
                  label: "worth a look",
                  tone: stat.watch > 0 ? "warn" : undefined,
                },
              ]}
            />
            <button
              type="button"
              className="t-body press"
              data-testid="reset-layout"
              onClick={() => setZoom(1)}
              style={{
                display: "flex", alignItems: "center", gap: "var(--sp-2)",
                height: "var(--hit-min)", padding: "0 var(--sp-3)",
                border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                background: "transparent", color: "var(--mut)", cursor: "pointer",
              }}
            >
              <Icon name="RotateCcw" size={14} />
              Reset layout
            </button>
          </div>
        }
      />

      {/* The design's own note: this build does not check signatures, so the
          "unsigned" count it shows cannot be computed. Saying so is better
          than a third number nobody can trace. */}
      <p className="t-meta" style={{ margin: "0 0 var(--sp-3)", color: "var(--dim)" }}>
        Signatures are not checked in this build, so no process is marked
        unsigned. CPU is the share of its own lifetime, which is what `ps`
        reports.
      </p>

      <div
        className="card"
        data-testid="services-canvas"
        style={{
          padding: 0,
          overflow: "auto",
          maxHeight: "34rem",
          // The dotted canvas the design draws the graph on.
          backgroundImage: "radial-gradient(var(--canvas-dot) 1px, transparent 1px)",
          backgroundSize: "16px 16px",
        }}
      >
        {laid.nodes.length === 0 ? (
          <p
            className="t-body"
            style={{ margin: 0, padding: "var(--sp-6)", textAlign: "center", color: "var(--dim)" }}
          >
            No processes yet. The Agent reads them from /proc on its next turn.
          </p>
        ) : (
          <svg
            viewBox={`0 0 ${laid.width} ${laid.height}`}
            width={laid.width * zoom}
            height={laid.height * zoom}
            role="img"
            aria-label={`Process tree, ${stat.processes} processes. The same processes are listed below.`}
            style={{ display: "block" }}
          >
            {laid.edges.map((e) => {
              const from = laid.nodes.find((n) => n.id === e.from);
              const to = laid.nodes.find((n) => n.id === e.to);
              if (!from || !to) return null;
              return (
                <path
                  key={`${e.from}>${e.to}`}
                  d={edgePath(from, to)}
                  fill="none"
                  stroke="var(--ln)"
                  strokeWidth={1}
                />
              );
            })}

            {laid.nodes.map((n) => {
              const tone =
                n.verdict === "flagged" ? "var(--hot)"
                  : n.verdict === "watch" ? "var(--warn)"
                    : n.connections !== null ? "var(--ok)" : "var(--dim)";
              return (
                <g key={n.id} data-testid={`node-${n.id}`}>
                  <rect
                    x={n.x} y={n.y} width={NODE_W} height={NODE_H}
                    rx={8}
                    fill="var(--srf)"
                    stroke={n.verdict === "flagged" ? "var(--hot)" : "var(--ln)"}
                    strokeWidth={n.verdict === "flagged" ? 1.5 : 1}
                  />
                  <circle cx={n.x + 14} cy={n.y + NODE_H / 2} r={3.5} fill={tone} />
                  <text
                    x={n.x + 26} y={n.y + NODE_H / 2 + 4}
                    fill="var(--ink)"
                    style={{ font: "400 12px var(--font-mono)" }}
                  >
                    {n.label}
                  </text>
                  <text
                    x={n.x + NODE_W - 12} y={n.y + NODE_H / 2 + 4}
                    textAnchor="end"
                    fill="var(--dim)"
                    style={{ font: "400 11px var(--font-mono)" }}
                  >
                    {n.cpuPercent.toFixed(1)}%
                  </text>
                </g>
              );
            })}
          </svg>
        )}
      </div>

      <p className="t-meta" style={{ margin: "var(--sp-2) 0 var(--sp-5)", color: "var(--dim)" }}>
        The same processes are listed below, where they can be searched and
        tabbed through.
      </p>

      <ServicesTree tree={tree} />
    </Page>
  );
}
