// Design-system composites — `01-frontend/01-ui-shell/design-system-components`,
// behaviour 1, second half (the first half is `primitives.tsx`).
//
// Per the tech spec these are SHELLS: "features fill data". A shell owns the
// layout, the tokens, the keyboard path and the accessible names; the feature
// section that renders it owns the meaning of the data. The point is that a
// table in the traffic view and a table in the labeling view are the same
// table, so a user learns one.
//
// The same four rules `components.test.tsx` enforces hold here: tokens only, a
// real focusable element for anything interactive, a required label on every
// icon-only control, and animation declared through tokens.css keyframes so
// both reduce-motion switches stop it.

import { useId, useState, type ReactNode } from "react";
import { Button, IconButton, type Tone } from "./components";
import { RiskBadge, type RiskLevel } from "./primitives";

const FG: Record<Tone, string> = {
  ok: "var(--ok)", hot: "var(--hot)", warn: "var(--warn)",
  info: "var(--info)", neutral: "var(--mut)",
};

// ---------------------------------------------------------------- DataTable
export interface DataColumn<R> {
  key: string;
  title: string;
  /** Returns rendered content; the shell never guesses how to format a field. */
  cell: (row: R) => ReactNode;
  sortable?: boolean;
}

export interface DataTableProps<R> {
  columns: readonly DataColumn<R>[];
  rows: readonly R[];
  rowKey: (row: R) => string;
  selectable?: boolean;
  selected?: ReadonlySet<string>;
  onToggleSelect?: (key: string) => void;
  onSort?: (key: string) => void;
  caption: string;
}

export function DataTable<R>({
  columns, rows, rowKey, selectable, selected, onToggleSelect, onSort, caption,
}: DataTableProps<R>) {
  return (
    <table style={{ width: "100%", borderCollapse: "collapse" }}>
      {/* A caption is how a screen reader user knows which of several tables
          they landed in; it is visually hidden by clipping, not by display:none,
          because display:none removes it from the accessibility tree too. */}
      <caption className="t-label"
               style={{ position: "absolute", width: 1, height: 1,
                        overflow: "hidden", clip: "rect(0 0 0 0)" }}>
        {caption}
      </caption>
      <thead>
        <tr>
          {selectable ? <th scope="col" /> : null}
          {columns.map((c) => (
            <th key={c.key} scope="col" className="t-label"
                style={{ textAlign: "left", padding: "var(--sp-2)",
                         borderBottom: "1px solid var(--ln)", color: "var(--mut)" }}>
              {c.sortable && onSort ? (
                <button type="button" className="t-label"
                        onClick={() => onSort(c.key)}
                        style={{ background: "transparent", border: "none",
                                 color: "var(--mut)", cursor: "pointer",
                                 minHeight: "var(--hit-min)" }}>
                  {c.title} ↕
                </button>
              ) : c.title}
            </th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((r) => {
          const k = rowKey(r);
          return (
            <tr key={k} style={{ borderBottom: "1px solid var(--ln-soft)" }}>
              {selectable ? (
                <td style={{ padding: "var(--sp-2)" }}>
                  <input type="checkbox" aria-label={`Select ${k}`}
                         checked={selected?.has(k) ?? false}
                         onChange={() => onToggleSelect?.(k)} />
                </td>
              ) : null}
              {columns.map((c) => (
                <td key={c.key} className="t-body"
                    style={{ padding: "var(--sp-2)", color: "var(--ink)" }}>
                  {c.cell(r)}
                </td>
              ))}
            </tr>
          );
        })}
      </tbody>
    </table>
  );
}

// ---------------------------------------------------------------- KeyValueList
export interface KeyValueItem {
  key: string;
  value: ReactNode;
  /** Where this fact can be inspected, if anywhere. */
  onOpen?: () => void;
}

export interface KeyValueListProps {
  items: readonly KeyValueItem[];
}

export function KeyValueList({ items }: KeyValueListProps) {
  return (
    <dl style={{ display: "grid", gridTemplateColumns: "auto 1fr",
                 gap: "var(--sp-1) var(--sp-3)", margin: 0 }}>
      {items.map((it) => (
        <div key={it.key} style={{ display: "contents" }}>
          <dt className="t-label" style={{ color: "var(--mut)" }}>{it.key}</dt>
          <dd className="t-code" style={{ margin: 0, color: "var(--ink)" }}>
            {it.onOpen ? (
              <button type="button" className="t-code" onClick={it.onOpen}
                      style={{ background: "transparent", border: "none",
                               color: "var(--info)", cursor: "pointer",
                               padding: 0, textAlign: "left",
                               minHeight: "var(--hit-min)" }}>
                {it.value}
              </button>
            ) : it.value}
          </dd>
        </div>
      ))}
    </dl>
  );
}

// ---------------------------------------------------------------- EventRow
export interface EventRowFields {
  id: string;
  time: string;
  category: string;
  action: string;
  summary: string;
  outcome?: "success" | "failure" | "unknown";
}

export interface EventRowProps {
  event: EventRowFields;
  onOpen?: (id: string) => void;
}

export function EventRow({ event, onOpen }: EventRowProps) {
  const body = (
    <>
      <span className="t-meta" style={{ color: "var(--dim)" }}>{event.time}</span>
      <span className="t-label" style={{ color: "var(--info)" }}>{event.category}</span>
      <span className="t-code" style={{ color: "var(--ink)" }}>{event.action}</span>
      <span className="t-body" style={{ color: "var(--mut)" }}>{event.summary}</span>
    </>
  );
  const style = {
    display: "flex", gap: "var(--sp-3)", alignItems: "center",
    padding: "var(--sp-1) var(--sp-2)", width: "100%",
    borderBottom: "1px solid var(--ln-soft)",
    background: "transparent", textAlign: "left" as const,
  };
  return onOpen ? (
    <button type="button" data-testid={`event-row-${event.id}`}
            onClick={() => onOpen(event.id)}
            style={{ ...style, border: "none", cursor: "pointer",
                     minHeight: "var(--hit-min)" }}>
      {body}
    </button>
  ) : (
    <div data-testid={`event-row-${event.id}`} style={style}>{body}</div>
  );
}

// ---------------------------------------------------------------- AlertCard
export interface AlertSummary {
  id: string;
  risk: RiskLevel;
  /** One plain sentence. Never model output rendered as markup (P5). */
  headline: string;
  why: string;
  technical?: ReactNode;
}

export interface AlertCardProps {
  alert: AlertSummary;
  actions?: ReactNode;
}

export function AlertCard({ alert, actions }: AlertCardProps) {
  const [open, setOpen] = useState(false);
  const detailsId = useId();
  return (
    <article data-testid={`alert-${alert.id}`}
             style={{ border: "1px solid var(--ln)", borderRadius: "var(--r-lg)",
                      background: "var(--srf)", padding: "var(--sp-3)",
                      display: "grid", gap: "var(--sp-2)" }}>
      <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
        <RiskBadge level={alert.risk} />
        <h3 className="t-h3" style={{ margin: 0, color: "var(--ink)" }}>
          {alert.headline}
        </h3>
      </div>
      <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>{alert.why}</p>
      <div style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}>
        {actions}
        {alert.technical ? (
          <Button onClick={() => setOpen((v) => !v)} tone="info">
            {open ? "Hide details" : "Show details"}
          </Button>
        ) : null}
      </div>
      {open && alert.technical ? (
        <div id={detailsId} className="t-code" style={{ color: "var(--mut)" }}>
          {alert.technical}
        </div>
      ) : null}
    </article>
  );
}

// ---------------------------------------------------------------- PlanView
export type PlanStepState =
  | "pending" | "awaiting_confirm" | "running" | "succeeded" | "failed" | "denied";

export interface PlanStepView {
  id: string;
  title: string;
  state: PlanStepState;
  destructive: boolean;
  /** Why it was denied, when it was. */
  reason?: string | null;
}

export interface PlanDraftView {
  id: string;
  title: string;
  steps: readonly PlanStepView[];
  /** How to put it back, in plain language. Empty means it cannot be undone. */
  undo?: string | null;
}

export interface PlanViewProps {
  plan: PlanDraftView;
  /** Absent in the `card` variant: a plan card can only be OPENED, never run. */
  onConfirmStep?: (stepId: string) => void;
  variant?: "full" | "card";
  onReview?: () => void;
}

const STEP_TONE: Record<PlanStepState, Tone> = {
  pending: "neutral", awaiting_confirm: "hot", running: "info",
  succeeded: "ok", failed: "hot", denied: "neutral",
};

export function PlanView({ plan, onConfirmStep, variant = "full", onReview }: PlanViewProps) {
  // In the `card` variant there is no confirm control at ALL, not a disabled
  // one. P3 says a human decides; a disabled button is one prop away from
  // deciding for them.
  const card = variant === "card";
  return (
    <section data-testid={`plan-${plan.id}`} data-variant={variant}
             style={{ border: "1px solid var(--ln)", borderRadius: "var(--r-lg)",
                      padding: "var(--sp-3)", display: "grid", gap: "var(--sp-2)" }}>
      <h3 className="t-h3" style={{ margin: 0, color: "var(--ink)" }}>{plan.title}</h3>
      <ol style={{ margin: 0, paddingLeft: "var(--sp-5)" }}>
        {plan.steps.map((s) => (
          <li key={s.id} className="t-body" style={{ color: FG[STEP_TONE[s.state]] }}>
            <span style={{ textDecoration: s.state === "denied" ? "line-through" : "none" }}>
              {s.title}
            </span>
            {s.destructive ? (
              <span className="t-label" style={{ color: "var(--hot)" }}> DESTRUCTIVE</span>
            ) : null}
            {s.reason ? (
              <span className="t-meta" style={{ color: "var(--mut)" }}> — {s.reason}</span>
            ) : null}
            {!card && s.state === "awaiting_confirm" && onConfirmStep ? (
              <Button onClick={() => onConfirmStep(s.id)} tone="hot" variant="filled">
                Confirm
              </Button>
            ) : null}
          </li>
        ))}
      </ol>
      <p className="t-meta" style={{ margin: 0, color: "var(--mut)" }}>
        {plan.undo ? `How to undo: ${plan.undo}` : "This cannot be undone."}
      </p>
      {card ? (
        <>
          <Button onClick={() => onReview?.()} tone="info">Review plan</Button>
          <p className="t-meta" style={{ margin: 0, color: "var(--mut)" }}>
            Nothing happens until you review and confirm this plan.
          </p>
        </>
      ) : null}
    </section>
  );
}

// ---------------------------------------------------------------- ConfirmDialog
export interface ConfirmDialogProps {
  title: string;
  /** Exactly what will change, in plain language. */
  what: string;
  reversible: boolean;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialog({
  title, what, reversible, onConfirm, onCancel,
}: ConfirmDialogProps) {
  return (
    <div role="dialog" aria-modal="true" aria-label={title}
         style={{ border: "1px solid var(--hot)", borderRadius: "var(--r-lg)",
                  background: "var(--srf)", padding: "var(--sp-4)",
                  display: "grid", gap: "var(--sp-3)" }}>
      <h2 className="t-h3" style={{ margin: 0, color: "var(--ink)" }}>{title}</h2>
      <p className="t-body" style={{ margin: 0, color: "var(--ink)" }}>{what}</p>
      <p className="t-meta" style={{ margin: 0,
                                     color: reversible ? "var(--mut)" : "var(--hot)" }}>
        {reversible ? "This can be undone." : "This cannot be undone."}
      </p>
      <div style={{ display: "flex", gap: "var(--sp-2)" }}>
        <Button onClick={onCancel}>Cancel</Button>
        <Button onClick={onConfirm} tone={reversible ? "ok" : "hot"} variant="filled">
          {title}
        </Button>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------- TerminalBlock
export interface TerminalBlockData {
  id: string;
  command: string;
  output: string;
  exit_code: number;
  duration_ms: number;
}

export interface TerminalBlockProps {
  block: TerminalBlockData;
  actions?: ReactNode;
}

export function TerminalBlock({ block, actions }: TerminalBlockProps) {
  const ok = block.exit_code === 0;
  return (
    <section data-testid={`block-${block.id}`}
             style={{ border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                      background: "var(--srf)", overflow: "hidden" }}>
      <header className="t-code"
              style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center",
                       padding: "var(--sp-2)", color: "var(--ink)",
                       borderBottom: "1px solid var(--ln-soft)" }}>
        <span aria-hidden="true" style={{ color: "var(--ok)" }}>❯</span>
        <span>{block.command}</span>
        <span className="t-label" style={{ marginLeft: "auto",
                                           color: ok ? "var(--ok)" : "var(--hot)" }}>
          exit {block.exit_code} · {block.duration_ms} ms
        </span>
        {actions}
      </header>
      {/* <pre> keeps captured output as DATA: whitespace preserved, nothing
          parsed. Output is never trusted (P5). */}
      <pre className="t-code" style={{ margin: 0, padding: "var(--sp-2)",
                                       color: "var(--mut)", whiteSpace: "pre-wrap" }}>
        {block.output}
      </pre>
    </section>
  );
}

// ---------------------------------------------------------------- TerminalInput
export interface TerminalInputProps {
  placeholder: string;
  value: string;
  label: string;
  onChange: (next: string) => void;
  onSubmit?: (value: string) => void;
  disabled?: boolean;
}

export function TerminalInput({
  placeholder, value, label, onChange, onSubmit, disabled,
}: TerminalInputProps) {
  return (
    <form
      onSubmit={(e) => { e.preventDefault(); onSubmit?.(value); }}
      style={{ display: "flex", gap: "var(--sp-2)", alignItems: "center" }}
    >
      <input
        type="text"
        aria-label={label}
        placeholder={placeholder}
        value={value}
        disabled={disabled}
        onChange={(e) => onChange(e.target.value)}
        className="t-code"
        style={{ flex: 1, minHeight: "var(--hit-min)", background: "transparent",
                 color: "var(--ink)", border: "1px solid var(--ln)",
                 borderRadius: "var(--r-md)", padding: "0 var(--sp-2)" }}
      />
      <Button type="submit" disabled={disabled} tone="ok">Run</Button>
    </form>
  );
}

// ---------------------------------------------------------------- DiffView
export interface DiffLine {
  kind: "add" | "remove" | "context";
  text: string;
}

export interface ChangeSet {
  path: string;
  /** One sentence a non-coder can read. */
  explanation: string;
  lines: readonly DiffLine[];
}

export interface DiffViewProps {
  changeSet: ChangeSet;
}

const DIFF_TONE: Record<DiffLine["kind"], string> = {
  add: "var(--ok)", remove: "var(--hot)", context: "var(--mut)",
};
const DIFF_SIGN: Record<DiffLine["kind"], string> = {
  add: "+", remove: "-", context: " ",
};

export function DiffView({ changeSet }: DiffViewProps) {
  return (
    <section style={{ display: "grid", gap: "var(--sp-2)" }}>
      <h3 className="t-code" style={{ margin: 0, color: "var(--ink)" }}>
        {changeSet.path}
      </h3>
      <p className="t-body" style={{ margin: 0, color: "var(--mut)" }}>
        {changeSet.explanation}
      </p>
      <pre className="t-code" style={{ margin: 0, whiteSpace: "pre-wrap" }}>
        {changeSet.lines.map((l, i) => (
          <span key={i} style={{ color: DIFF_TONE[l.kind], display: "block" }}>
            {DIFF_SIGN[l.kind]}{l.text}
          </span>
        ))}
      </pre>
    </section>
  );
}

// ---------------------------------------------------------------- CanvasNode
export interface CanvasNodeData {
  id: string;
  title: string;
  subtitle?: string;
  badge?: string;
  ports: { in: number; out: number };
  state?: "idle" | "running" | "failed";
}

export interface CanvasNodeProps {
  node: CanvasNodeData;
  onOpen?: (id: string) => void;
}

export function CanvasNode({ node, onOpen }: CanvasNodeProps) {
  const tone: Tone =
    node.state === "failed" ? "hot" : node.state === "running" ? "info" : "neutral";
  return (
    <button
      type="button"
      data-testid={`node-${node.id}`}
      onClick={() => onOpen?.(node.id)}
      style={{ display: "grid", gap: "var(--sp-1)", textAlign: "left",
               minWidth: 160, minHeight: "var(--hit-min)", padding: "var(--sp-2)",
               borderRadius: "var(--r-md)", border: `1px solid ${FG[tone]}`,
               background: "var(--srf)", cursor: "pointer" }}
    >
      <span className="t-label" style={{ color: "var(--ink)" }}>{node.title}</span>
      {node.subtitle ? (
        <span className="t-meta" style={{ color: "var(--mut)" }}>{node.subtitle}</span>
      ) : null}
      {node.badge ? (
        <span className="t-label" style={{ color: FG[tone] }}>{node.badge}</span>
      ) : null}
      <span className="t-meta" style={{ color: "var(--dim)" }}>
        {node.ports.in} in · {node.ports.out} out
      </span>
    </button>
  );
}

// ---------------------------------------------------------------- CanvasEdge
export interface CanvasEdgeProps {
  active: boolean;
  from: { x: number; y: number };
  to: { x: number; y: number };
  label?: string;
}

export function CanvasEdge({ active, from, to, label }: CanvasEdgeProps) {
  return (
    <svg aria-hidden={label ? undefined : "true"} role={label ? "img" : undefined}
         aria-label={label} style={{ position: "absolute", inset: 0,
                                     pointerEvents: "none", overflow: "visible" }}>
      <line
        x1={from.x} y1={from.y} x2={to.x} y2={to.y}
        stroke={active ? "var(--ok)" : "var(--ln)"}
        strokeWidth={active ? 2 : 1}
        strokeDasharray={active ? "6 6" : undefined}
        // The flow animation is a tokens.css keyframe, so both reduce-motion
        // switches stop it. An inline @keyframes could not be reached by them.
        style={{ animation: active ? "ckFlow 1.2s linear infinite" : undefined }}
      />
    </svg>
  );
}

// ---------------------------------------------------------------- CommandPalette
export interface CommandEntry {
  id: string;
  title: string;
  keywords?: readonly string[];
  /** Set when the command maps to an Agent tool, so the palette can say so. */
  tool?: string | null;
  run: () => void;
}

export interface CommandPaletteProps {
  commands: readonly CommandEntry[];
  query: string;
  onQueryChange: (q: string) => void;
  onClose: () => void;
  /** Entries the owning view puts above the matches, e.g. "Ask Symbiot: …". */
  leading?: readonly CommandEntry[];
}

export function matchCommands(
  commands: readonly CommandEntry[], query: string,
): CommandEntry[] {
  const q = query.trim().toLowerCase();
  if (q === "") return [...commands];
  return commands.filter(
    (c) =>
      c.title.toLowerCase().includes(q) ||
      (c.keywords ?? []).some((k) => k.toLowerCase().includes(q)),
  );
}

export function CommandPalette({
  commands, query, onQueryChange, onClose, leading = [],
}: CommandPaletteProps) {
  const matches = [...leading, ...matchCommands(commands, query)];
  return (
    <div role="dialog" aria-modal="true" aria-label="Command palette"
         onKeyDown={(e) => { if (e.key === "Escape") onClose(); }}
         style={{ display: "grid", gap: "var(--sp-2)", padding: "var(--sp-3)",
                  background: "var(--srf)", border: "1px solid var(--ln)",
                  borderRadius: "var(--r-lg)", boxShadow: "var(--shadow)" }}>
      <input
        type="text"
        aria-label="Search commands"
        value={query}
        onChange={(e) => onQueryChange(e.target.value)}
        placeholder="run a command — or just say what you want"
        className="t-body"
        style={{ minHeight: "var(--hit-min)", background: "transparent",
                 color: "var(--ink)", border: "1px solid var(--ln)",
                 borderRadius: "var(--r-md)", padding: "0 var(--sp-2)" }}
      />
      <ul role="listbox" aria-label="Commands"
          style={{ listStyle: "none", margin: 0, padding: 0,
                   display: "grid", gap: "var(--sp-1)" }}>
        {matches.map((c) => (
          <li key={c.id} role="option" aria-selected={false}>
            <button type="button" className="t-body" onClick={c.run}
                    style={{ width: "100%", textAlign: "left",
                             minHeight: "var(--hit-min)", background: "transparent",
                             border: "none", color: "var(--ink)", cursor: "pointer",
                             padding: "0 var(--sp-2)" }}>
              {c.title}
              {c.tool ? (
                <span className="t-label" style={{ color: "var(--mut)" }}> {c.tool}</span>
              ) : null}
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}

// ---------------------------------------------------------------- HopChain
export interface RouteHop {
  index: number;
  country_iso_code: string;
  city_name?: string | null;
  rtt_ms?: number | null;
  unusual?: boolean;
}

export interface HopChainProps {
  route: readonly RouteHop[];
}

export function HopChain({ route }: HopChainProps) {
  return (
    <ol style={{ display: "flex", gap: "var(--sp-1)", listStyle: "none",
                 margin: 0, padding: 0, flexWrap: "wrap" }}>
      {route.map((h) => (
        <li key={h.index} className="t-label"
            data-unusual={h.unusual ? "true" : "false"}
            style={{ padding: "0 var(--sp-2)", borderRadius: "var(--r-pill)",
                     border: `1px solid ${h.unusual ? "var(--warn)" : "var(--ln)"}`,
                     background: h.unusual ? "var(--warn-bg)" : "transparent",
                     color: h.unusual ? "var(--warn)" : "var(--mut)" }}>
          {h.country_iso_code}
          {h.rtt_ms === null || h.rtt_ms === undefined ? null : ` ${h.rtt_ms} ms`}
        </li>
      ))}
    </ol>
  );
}

// ---------------------------------------------------------------- ProcessRollupRow
export interface ProcessRollup {
  program: string;
  pid?: number | null;
  connections: number;
  ok: number;
  watch: number;
  flagged: number;
  /** One sentence: "clean", "3 connections worth a look", … */
  verdict: string;
}

export interface ProcessRollupRowProps {
  rollup: ProcessRollup;
  onOpen?: () => void;
}

export function ProcessRollupRow({ rollup, onOpen }: ProcessRollupRowProps) {
  const total = Math.max(rollup.ok + rollup.watch + rollup.flagged, 1);
  const bar = (
    <span aria-hidden="true" style={{ display: "flex", width: 80, height: 6,
                                      borderRadius: "var(--r-pill)",
                                      overflow: "hidden" }}>
      <span style={{ flex: rollup.ok / total, background: "var(--ok)" }} />
      <span style={{ flex: rollup.watch / total, background: "var(--warn)" }} />
      <span style={{ flex: rollup.flagged / total, background: "var(--hot)" }} />
    </span>
  );
  const content = (
    <>
      <span className="t-body" style={{ color: "var(--ink)" }}>{rollup.program}</span>
      <span className="t-meta" style={{ color: "var(--mut)" }}>
        {rollup.connections} connections
      </span>
      {bar}
      <span className="t-meta" style={{ color: "var(--mut)" }}>{rollup.verdict}</span>
    </>
  );
  const style = { display: "flex", gap: "var(--sp-3)", alignItems: "center",
                  width: "100%", textAlign: "left" as const,
                  padding: "var(--sp-1) var(--sp-2)", background: "transparent" };
  return onOpen ? (
    <button type="button" onClick={onOpen} data-testid={`rollup-${rollup.program}`}
            style={{ ...style, border: "none", cursor: "pointer",
                     minHeight: "var(--hit-min)" }}>
      {content}
    </button>
  ) : (
    <div data-testid={`rollup-${rollup.program}`} style={style}>{content}</div>
  );
}

// ---------------------------------------------------------------- DestinationRow
export interface DestinationSummary {
  id: string;
  city_name?: string | null;
  country_iso_code?: string | null;
  ip: string;
  process?: string | null;
  pid?: number | null;
  flagged: boolean;
}

export interface DestinationRowProps {
  destination: DestinationSummary;
  history?: ReactNode;
  onOpen?: (id: string) => void;
}

export function DestinationRow({ destination, history, onOpen }: DestinationRowProps) {
  const place = [destination.city_name, destination.country_iso_code]
    .filter(Boolean).join(", ") || destination.ip;
  const content = (
    <>
      <span className="t-body" style={{ color: "var(--ink)" }}>{place}</span>
      {destination.flagged ? (
        <span className="t-label" style={{ color: "var(--hot)" }}>FLAGGED</span>
      ) : null}
      {destination.process ? (
        <span className="t-code" style={{ color: "var(--mut)" }}>
          {destination.process}
          {destination.pid === null || destination.pid === undefined
            ? "" : ` (pid ${destination.pid})`}
        </span>
      ) : null}
      <span className="t-code" style={{ color: "var(--mut)" }}>{destination.ip}</span>
      {history}
    </>
  );
  const style = { display: "flex", gap: "var(--sp-3)", alignItems: "center",
                  width: "100%", textAlign: "left" as const,
                  padding: "var(--sp-1) var(--sp-2)", background: "transparent" };
  return onOpen ? (
    <button type="button" data-testid={`destination-${destination.id}`}
            onClick={() => onOpen(destination.id)}
            style={{ ...style, border: "none", cursor: "pointer",
                     minHeight: "var(--hit-min)" }}>
      {content}
    </button>
  ) : (
    <div data-testid={`destination-${destination.id}`} style={style}>{content}</div>
  );
}

// ---------------------------------------------------------------- ConsentPanel
export interface ConsentItem {
  id: string;
  /** What is turned on, and what leaves the machine because of it. */
  title: string;
  detail: string;
}

export interface ConsentPanelProps {
  items: readonly ConsentItem[];
  /** The sentence the user must tick. Consent is never pre-ticked. */
  ackText: string;
  onConfirm: () => void;
  onCancel?: () => void;
}

export function ConsentPanel({ items, ackText, onConfirm, onCancel }: ConsentPanelProps) {
  // The acknowledgement starts UNTICKED and the confirm button stays disabled
  // until it is ticked. Pre-ticking turns full disclosure into a formality,
  // which is the whole thing this panel exists to prevent.
  const [acked, setAcked] = useState(false);
  return (
    <section style={{ border: "1px solid var(--warn)", borderRadius: "var(--r-lg)",
                      padding: "var(--sp-4)", display: "grid", gap: "var(--sp-3)" }}>
      <ul style={{ margin: 0, paddingLeft: "var(--sp-5)" }}>
        {items.map((it) => (
          <li key={it.id} className="t-body" style={{ color: "var(--ink)" }}>
            <strong>{it.title}</strong>
            <span style={{ color: "var(--mut)" }}> — {it.detail}</span>
          </li>
        ))}
      </ul>
      <label className="t-body" style={{ display: "flex", gap: "var(--sp-2)",
                                         color: "var(--ink)" }}>
        <input type="checkbox" checked={acked}
               onChange={(e) => setAcked(e.target.checked)} />
        {ackText}
      </label>
      <div style={{ display: "flex", gap: "var(--sp-2)" }}>
        {onCancel ? <Button onClick={onCancel}>Cancel</Button> : null}
        <Button onClick={onConfirm} disabled={!acked} tone="warn" variant="filled">
          Turn it on
        </Button>
      </div>
    </section>
  );
}

// ---------------------------------------------------------------- NotebookCell
export interface NotebookCellData {
  id: string;
  kind: "markdown" | "command";
  source: string;
  output?: string | null;
}

export interface NotebookCellProps {
  cell: NotebookCellData;
  onRun?: (id: string) => void;
  onRemove?: (id: string) => void;
}

export function NotebookCell({ cell, onRun, onRemove }: NotebookCellProps) {
  return (
    <section data-testid={`cell-${cell.id}`} data-kind={cell.kind}
             style={{ border: "1px solid var(--ln)", borderRadius: "var(--r-md)",
                      padding: "var(--sp-2)", display: "grid", gap: "var(--sp-2)" }}>
      {/* Markdown source is shown as TEXT, not rendered. A notebook cell can
          hold captured content, and captured content is data (P5). */}
      <pre className="t-code" style={{ margin: 0, whiteSpace: "pre-wrap",
                                       color: "var(--ink)" }}>
        {cell.source}
      </pre>
      <div style={{ display: "flex", gap: "var(--sp-2)" }}>
        {cell.kind === "command" && onRun ? (
          <Button onClick={() => onRun(cell.id)} tone="ok">Run</Button>
        ) : null}
        {onRemove ? (
          <IconButton label={`Remove cell ${cell.id}`} icon="⌫"
                      onClick={() => onRemove(cell.id)} />
        ) : null}
      </div>
      {cell.output ? (
        <pre className="t-code" style={{ margin: 0, whiteSpace: "pre-wrap",
                                         color: "var(--mut)" }}>
          {cell.output}
        </pre>
      ) : null}
    </section>
  );
}
