// Laying the process tree out on a canvas.
//
// Ported from `design/prototype.js` (`gModel`, the `kind === 'services'`
// branch): the tree is flattened in pre-order, a node sits at
// `x = 150 + depth * 290`, `y = 40 + index * 50`, and each node joins the
// last node seen at the depth above — which is its parent, because pre-order
// visits a parent before its children.
//
// Deterministic, not force-directed. A force layout would move every process
// whenever one exits, and the tree would reshuffle under the cursor on every
// poll; the whole point of this screen is seeing what started what, and that
// shape is already a tree.

import type { ProcessNode } from "../types";

export const NODE_W = 250;
export const NODE_H = 38;
const COL = 290;
const ROW = 50;
const X0 = 150;
const Y0 = 40;

export interface LaidNode {
  id: string;
  /** The process name as it will be drawn. */
  label: string;
  pid: number;
  depth: number;
  x: number;
  y: number;
  cpuPercent: number;
  /** The sub-line: the Agent's own description of the process. */
  description: string;
  /** Network activity, when the process has any. */
  connections: number | null;
  /** Worst verdict among its destinations, or null when it has none. */
  verdict: "ok" | "watch" | "flagged" | null;
}

export interface LaidEdge {
  from: string;
  to: string;
}

export interface Layout {
  nodes: LaidNode[];
  edges: LaidEdge[];
  width: number;
  height: number;
}

/**
 * Flatten and place.
 *
 * The id is `name:pid` rather than the pid alone: a pid is reused, and two
 * nodes with the same React key would make the second one vanish.
 */
export function layout(tree: readonly ProcessNode[]): Layout {
  const nodes: LaidNode[] = [];
  const edges: LaidEdge[] = [];
  // The last id seen at each depth. Pre-order means the entry at `depth - 1`
  // is this node's parent.
  const stack: string[] = [];
  let row = 0;
  let maxDepth = 0;

  const walk = (n: ProcessNode, depth: number) => {
    const id = `${n.name}:${n.pid}`;
    const worst = n.rollup
      ? n.rollup.byVerdict.flagged > 0
        ? "flagged"
        : n.rollup.byVerdict.watch > 0
          ? "watch"
          : "ok"
      : null;
    nodes.push({
      id,
      label: n.name,
      pid: n.pid,
      depth,
      x: X0 + depth * COL,
      y: Y0 + row * ROW,
      cpuPercent: n.cpuPercent,
      description: n.description,
      connections: n.rollup ? n.rollup.connections : null,
      verdict: worst,
    });
    row += 1;
    maxDepth = Math.max(maxDepth, depth);
    stack[depth] = id;
    if (depth > 0 && stack[depth - 1]) {
      edges.push({ from: stack[depth - 1], to: id });
    }
    for (const c of n.children) walk(c, depth + 1);
  };

  for (const r of tree) walk(r, 0);

  return {
    nodes,
    edges,
    width: X0 + maxDepth * COL + NODE_W + X0,
    height: Math.max(Y0 * 2 + row * ROW, 200),
  };
}

/**
 * The connector between a parent and a child: down from the parent's left
 * edge, then across into the child.
 *
 * An elbow rather than a straight line, which is what the design draws and
 * what makes a deep tree readable — forty diagonal lines crossing each other
 * say nothing about who started what.
 */
export function edgePath(from: LaidNode, to: LaidNode): string {
  const x1 = from.x + 12;
  const y1 = from.y + NODE_H;
  const y2 = to.y + NODE_H / 2;
  const x2 = to.x;
  return `M${x1} ${y1}V${y2}H${x2}`;
}

/** How many processes, how many using the network, how many worth a look. */
export function counts(tree: readonly ProcessNode[]): {
  processes: number;
  networked: number;
  watch: number;
} {
  let processes = 0;
  let networked = 0;
  let watch = 0;
  const walk = (n: ProcessNode) => {
    processes += 1;
    if (n.rollup) {
      networked += 1;
      if (n.rollup.byVerdict.flagged > 0 || n.rollup.byVerdict.watch > 0) watch += 1;
    }
    n.children.forEach(walk);
  };
  tree.forEach(walk);
  return { processes, networked, watch };
}
