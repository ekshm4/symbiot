// `01-frontend/09-visual-views/services-tree`, behaviours 1, 5 and 6.
//
// PROCESS HIERARCHY — BACKGROUND SERVICES (PARENT → CHILD): the tree with
// name, sub-description, pid and CPU%, the once-a-second refresh that keeps
// expansion state, and the network sub-line from `network.process_rollup`.
//
// Behaviours 2, 3, 4 and 7 (the MALICIOUS/ANOMALY flags, QUARANTINE, the
// footer and the row menu) are the other half of this spec and are NOT here:
// every one of their actions goes through ActionUI, which does not exist yet.
// A QUARANTINE button that cannot propose anything is worse than none at all —
// it teaches a user that the control works.
//
// P5: process names and descriptions come from /proc and are attacker-
// influenced (a program chooses its own argv[0]). They are rendered as JSX
// children only, never as markup.

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Pill } from "../../../ui/components";
import {
  VERDICT_TONE,
  VERDICT_LABEL,
  rollupVerdict,
  verdictLine,
  type ProcessNode,
} from "../types";

export interface ServicesTreeProps {
  /**
   * The tree as `system_map.get_process_tree` last reported it. The component
   * THROTTLES what it renders rather than asking for data less often
   * (behaviour 5): the Agent pushes whenever the kernel tells it to, and
   * throttling the subscription instead would also delay the alert flags.
   */
  tree: readonly ProcessNode[];
  /** behaviour 5: "at most once per second". Injectable so the test can prove it. */
  refreshIntervalMs?: number;
}

/** Flatten for rendering, honouring collapsed subtrees. */
interface Row {
  node: ProcessNode;
  depth: number;
  hasChildren: boolean;
  expanded: boolean;
}

function flatten(
  nodes: readonly ProcessNode[],
  collapsed: ReadonlySet<number>,
  depth = 0,
  out: Row[] = [],
): Row[] {
  for (const node of nodes) {
    const hasChildren = node.children.length > 0;
    const expanded = hasChildren && !collapsed.has(node.pid);
    out.push({ node, depth, hasChildren, expanded });
    if (expanded) flatten(node.children, collapsed, depth + 1, out);
  }
  return out;
}

export function ServicesTree({ tree, refreshIntervalMs = 1000 }: ServicesTreeProps) {
  // behaviour 5: the DISPLAYED tree lags the incoming one by at most
  // `refreshIntervalMs`. `shown` is what is on screen; `pending` holds the
  // newest arrival until the window opens.
  const [shown, setShown] = useState<readonly ProcessNode[]>(tree);
  const pending = useRef<readonly ProcessNode[] | null>(null);

  useEffect(() => {
    pending.current = tree;
  }, [tree]);

  useEffect(() => {
    const id = setInterval(() => {
      if (pending.current !== null) {
        setShown(pending.current);
        pending.current = null;
      }
    }, refreshIntervalMs);
    return () => clearInterval(id);
  }, [refreshIntervalMs]);

  // behaviour 5: "keeps expansion state". Expansion is stored as the set of
  // COLLAPSED pids, not expanded ones, so a process that appears between two
  // refreshes shows its children by default instead of silently hiding a new
  // subtree — the one place in this view where a wrong default hides evidence.
  const [collapsed, setCollapsed] = useState<ReadonlySet<number>>(() => new Set<number>());

  const toggle = useCallback((pid: number) => {
    setCollapsed((prev) => {
      const next = new Set(prev);
      if (next.has(pid)) next.delete(pid);
      else next.add(pid);
      return next;
    });
  }, []);

  const rows = useMemo(() => flatten(shown, collapsed), [shown, collapsed]);

  return (
    <section
      data-testid="services-tree"
      style={{ display: "grid", gap: "var(--sp-3)", padding: "var(--sp-4)" }}
    >
      <h2 className="t-label" style={{ color: "var(--ink)", margin: 0 }}>
        PROCESS HIERARCHY — BACKGROUND SERVICES (PARENT → CHILD)
      </h2>

      {rows.length === 0 ? (
        <div className="t-body" data-testid="tree-empty" style={{ color: "var(--mut)" }}>
          Waiting for the process tree…
        </div>
      ) : (
        <ul
          role="tree"
          aria-label="Process hierarchy"
          data-testid="tree"
          style={{ listStyle: "none", margin: 0, padding: 0, display: "grid", gap: 1 }}
        >
          {rows.map((row) => {
            const r = row.node.rollup ?? null;
            // behaviour 6: ONLY a process with active connections gets a
            // sub-line. Showing "0 connections" on every quiet daemon would
            // bury the handful of processes that are actually talking.
            const showNet = r !== null && r.connections > 0;
            return (
              <li
                key={row.node.pid}
                role="treeitem"
                data-testid="tree-row"
                data-pid={row.node.pid}
                aria-level={row.depth + 1}
                aria-expanded={row.hasChildren ? row.expanded : undefined}
                style={{
                  paddingLeft: `calc(${row.depth} * var(--sp-5))`,
                  background: "var(--srf)",
                  borderRadius: "var(--r-sm)",
                }}
              >
                <div
                  style={{
                    display: "flex",
                    alignItems: "center",
                    gap: "var(--sp-2)",
                    padding: "var(--sp-1) var(--sp-3)",
                  }}
                >
                  {row.hasChildren ? (
                    <button
                      type="button"
                      onClick={() => toggle(row.node.pid)}
                      aria-label={`${row.expanded ? "Collapse" : "Expand"} ${row.node.name}`}
                      className="t-label"
                      style={{
                        minHeight: "var(--hit-min)",
                        minWidth: "var(--hit-min)",
                        background: "transparent",
                        border: "1px solid var(--ln)",
                        borderRadius: "var(--r-sm)",
                        color: "var(--mut)",
                        cursor: "pointer",
                      }}
                    >
                      {row.expanded ? "–" : "+"}
                    </button>
                  ) : (
                    <span style={{ width: "var(--hit-min)" }} />
                  )}
                  {/* behaviour 1: name · sub-description, then pid and CPU%. */}
                  <span className="t-code" data-testid="tree-row-main" style={{ color: "var(--ink)" }}>
                    {row.node.name} · {row.node.description}
                  </span>
                  <span className="t-meta" data-testid="tree-row-pid" style={{ color: "var(--mut)" }}>
                    pid {row.node.pid}
                  </span>
                  <span className="t-meta" data-testid="tree-row-cpu" style={{ color: "var(--mut)" }}>
                    {row.node.cpuPercent.toFixed(1)}%
                  </span>
                </div>

                {showNet ? (
                  <div
                    style={{
                      display: "flex",
                      alignItems: "center",
                      gap: "var(--sp-2)",
                      padding: "0 var(--sp-3) var(--sp-2) calc(var(--hit-min) + var(--sp-5))",
                    }}
                  >
                    {/* behaviour 6: the RiskBadge is for the WORST destination.
                        A "mostly clean" badge on a process with one flagged
                        endpoint would hide the only thing that matters. */}
                    <Pill tone={VERDICT_TONE[rollupVerdict(r)]}>
                      {VERDICT_LABEL[rollupVerdict(r)]}
                    </Pill>
                    <span
                      className="t-meta"
                      data-testid="network-subline"
                      data-pid={row.node.pid}
                      data-verdict={rollupVerdict(r)}
                      style={{ color: "var(--mut)" }}
                    >
                      {verdictLine(r)}
                    </span>
                  </div>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}
