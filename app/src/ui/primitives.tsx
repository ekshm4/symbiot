// Design-system primitives — `01-frontend/01-ui-shell/design-system-components`,
// behaviour 1: "Every component in component-library.md exists under
// `app/src/ui/` with typed props matching the table."
//
// This file holds the badges, status indicators and form controls from that
// table; `composites.tsx` holds the data and panel shells. Both obey the rules
// `components.test.tsx` already enforces, because those are the rules that make
// independent sections look like one product:
//   - no colour, size or font literal lives here (behaviour 2) — only tokens;
//   - anything clickable is a real <button>/<input>, so Tab reaches it and
//     tokens.css gives it the 2 px --hot focus ring (behaviour 3);
//   - an icon-only control takes a REQUIRED label prop (behaviour 4);
//   - animation is declared through tokens.css keyframes, which both
//     reduce-motion switches stop (behaviour 6).
//
// These are shells: per the tech spec, "features fill data". A shell still has
// to be honest about its own state, so where the component-library table asks
// for a single `mode`-style flag but a spec demands the flag be derived from
// facts, the facts win — see LocalBadge.

import type { CSSProperties, ReactNode } from "react";
import { useDismiss } from "./motion";
import { IconButton, type Tone } from "./components";

/** The tone each badge level maps to. Shared so two badges never disagree. */
const FG: Record<Tone, string> = {
  ok: "var(--ok)", hot: "var(--hot)", warn: "var(--warn)",
  info: "var(--info)", neutral: "var(--mut)",
};
const BG: Record<Tone, string> = {
  ok: "var(--ok-bg)", hot: "var(--hot-bg)", warn: "var(--warn-bg)",
  info: "var(--info-bg)", neutral: "var(--neutral-bg)",
};

function badgeStyle(tone: Tone): CSSProperties {
  return {
    display: "inline-flex",
    alignItems: "center",
    gap: "var(--sp-2)",
    padding: "0 var(--sp-2)",
    minHeight: "var(--hit-min)",
    borderRadius: "var(--r-sm)",
    border: "1px solid var(--ln)",
    background: BG[tone],
    color: FG[tone],
  };
}

// ---------------------------------------------------------------- ProjectSwitcher
export interface ProjectRef {
  id: string;
  name: string;
  state: "connected" | "connecting" | "offline";
}

export interface ProjectSwitcherProps {
  projects: readonly ProjectRef[];
  active: string | null;
  onSelect?: (id: string) => void;
}

export function ProjectSwitcher({ projects, active, onSelect }: ProjectSwitcherProps) {
  const current = projects.find((p) => p.id === active);
  return (
    <label
      className="t-label"
      style={{ display: "inline-flex", alignItems: "center", gap: "var(--sp-2)",
               color: "var(--mut)" }}
    >
      <span>Project</span>
      <select
        value={active ?? ""}
        onChange={(e) => onSelect?.(e.target.value)}
        className="t-label"
        style={{
          minHeight: "var(--hit-min)", background: "transparent",
          color: "var(--ink)", border: "1px solid var(--ln)",
          borderRadius: "var(--r-md)", padding: "0 var(--sp-2)",
        }}
      >
        {projects.length === 0 ? <option value="">no projects</option> : null}
        {projects.map((p) => (
          <option key={p.id} value={p.id}>{p.name}</option>
        ))}
      </select>
      <span style={{ color: FG[current?.state === "connected" ? "ok" : "neutral"] }}>
        {(current?.state ?? "offline").toUpperCase()}
      </span>
    </label>
  );
}

// ---------------------------------------------------------------- StatusPill
export interface StatusPillProps {
  state: "capturing" | "paused" | "offline";
  latencyMs?: number | null;
  onClick?: () => void;
  /** Named separately because the pill's TEXT is its state, not its action. */
  actionLabel?: string;
}

const PILL: Record<StatusPillProps["state"], { tone: Tone; text: string }> = {
  capturing: { tone: "hot", text: "CAPTURING" },
  paused: { tone: "warn", text: "PAUSED" },
  offline: { tone: "neutral", text: "OFFLINE" },
};

export function StatusPill({ state, latencyMs, onClick, actionLabel }: StatusPillProps) {
  const { tone, text } = PILL[state];
  const body = (
    <>
      <span
        aria-hidden="true"
        style={{
          width: 8, height: 8, borderRadius: "var(--r-round)", background: FG[tone],
          // Only the live state pulses (motion-and-states §2: motion shows
          // liveness, never decoration).
          animation: state === "capturing" ? "ckPulse 1.1s infinite" : undefined,
        }}
      />
      {text}
      {latencyMs === null || latencyMs === undefined ? null : (
        <span style={{ color: "var(--mut)" }}>{latencyMs} ms</span>
      )}
    </>
  );
  const style: CSSProperties = {
    ...badgeStyle(tone), borderRadius: "var(--r-pill)", padding: "0 var(--sp-3)",
  };
  return onClick ? (
    <button type="button" className="t-label" style={style} onClick={onClick}
            aria-label={actionLabel} title={actionLabel}>
      {body}
    </button>
  ) : (
    <span className="t-label" style={style}>{body}</span>
  );
}

// ---------------------------------------------------------------- LocalBadge
/**
 * status-bar behaviour 3: the badge reads "127.0.0.1 ONLY · NOTHING LEAVES THIS
 * MACHINE" only when no cloud model is enabled AND no remote Agent is
 * connected; otherwise it names which of those is active, in amber.
 *
 * The component-library table lists this as `mode: local|cloud`. It takes the
 * FACTS instead, deliberately. A `mode` prop can be passed "local" while a
 * cloud model is enabled, and a badge that always promises nothing leaves the
 * machine is worse than no badge at all: it is the one claim a user cannot
 * verify for themselves. Deriving `mode` here means the only way to show
 * "NOTHING LEAVES THIS MACHINE" is for it to be true.
 */
export interface LocalBadgeProps {
  /** Display names of the cloud models that are enabled RIGHT NOW. */
  cloudModels: readonly string[];
  /** Names of connected Agents that are not this machine. */
  remoteAgents: readonly string[];
}

export const LOCAL_ONLY_TEXT = "127.0.0.1 ONLY · NOTHING LEAVES THIS MACHINE";

export function localBadgeMode(p: LocalBadgeProps): "local" | "cloud" {
  return p.cloudModels.length > 0 || p.remoteAgents.length > 0 ? "cloud" : "local";
}

export function LocalBadge({ cloudModels, remoteAgents }: LocalBadgeProps) {
  const mode = localBadgeMode({ cloudModels, remoteAgents });
  if (mode === "local") {
    return (
      <span className="t-label" data-testid="local-badge" data-mode="local"
            style={badgeStyle("ok")}>
        {LOCAL_ONLY_TEXT}
      </span>
    );
  }
  // Name what is active, so the user knows WHAT to turn off, not just that
  // something is on.
  const parts: string[] = [];
  if (cloudModels.length > 0) parts.push(`CLOUD AI · ${cloudModels.join(", ")}`);
  if (remoteAgents.length > 0) parts.push(`REMOTE AGENT · ${remoteAgents.join(", ")}`);
  return (
    <span className="t-label" data-testid="local-badge" data-mode="cloud"
          style={badgeStyle("warn")}>
      {parts.join(" · ")}
    </span>
  );
}

// ---------------------------------------------------------------- RiskBadge
export type RiskLevel = "FYI" | "WATCH" | "ACT NOW";

export interface RiskBadgeProps {
  level: RiskLevel;
}

const RISK_TONE: Record<RiskLevel, Tone> = {
  FYI: "info", WATCH: "warn", "ACT NOW": "hot",
};

export function RiskBadge({ level }: RiskBadgeProps) {
  return (
    // `data-level` so a test can assert the level without matching the text,
    // which is how 03-user-layer's OverallStatus test reads it.
    <span className="t-label" data-testid="risk-badge" data-level={level}
          style={badgeStyle(RISK_TONE[level])}>
      {level}
    </span>
  );
}

// ---------------------------------------------------------------- LabelChip
export type LabelName = "NORMAL" | "SUSPICIOUS" | "ANOMALY" | "EXCLUDE";

export interface LabelChipProps {
  label: LabelName;
  selectable?: boolean;
  selected?: boolean;
  onSelect?: (label: LabelName) => void;
}

const LABEL_TONE: Record<LabelName, Tone> = {
  NORMAL: "ok", SUSPICIOUS: "warn", ANOMALY: "hot", EXCLUDE: "neutral",
};

export function LabelChip({ label, selectable, selected, onSelect }: LabelChipProps) {
  const style = { ...badgeStyle(LABEL_TONE[label]), padding: "0 var(--sp-3)" };
  if (!selectable) {
    return <span className="t-label" style={style}>{label}</span>;
  }
  return (
    <button
      type="button"
      className="t-label"
      aria-pressed={selected ?? false}
      onClick={() => onSelect?.(label)}
      style={{ ...style, borderColor: selected ? FG[LABEL_TONE[label]] : "var(--ln)",
               cursor: "pointer" }}
    >
      {label}
    </button>
  );
}

// ---------------------------------------------------------------- Toggle
export interface ToggleProps {
  checked: boolean;
  label: string;
  onChange?: (next: boolean) => void;
  disabled?: boolean;
}

export function Toggle({ checked, label, onChange, disabled }: ToggleProps) {
  // role="switch" on a real <button>: Tab reaches it, Space and Enter work, and
  // the state is announced. A styled <div> would look identical and be invisible
  // to the keyboard and to a screen reader.
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      title={label}
      disabled={disabled}
      onClick={() => onChange?.(!checked)}
      className="t-label"
      style={{
        display: "inline-flex", alignItems: "center", gap: "var(--sp-2)",
        minHeight: "var(--hit-min)", padding: "0 var(--sp-2)",
        borderRadius: "var(--r-pill)", border: "1px solid var(--ln)",
        background: checked ? "var(--ok-bg)" : "transparent",
        color: checked ? "var(--ok)" : "var(--mut)",
        cursor: disabled ? "not-allowed" : "pointer",
        opacity: disabled ? 0.5 : 1,
      }}
    >
      <span aria-hidden="true"
            style={{ width: 8, height: 8, borderRadius: "var(--r-round)",
                     background: checked ? "var(--ok)" : "var(--dim)" }} />
      <span>{label}</span>
    </button>
  );
}

// ---------------------------------------------------------------- Slider
export interface SliderProps {
  min: number;
  max: number;
  step?: number;
  unit?: string;
  value: number;
  label: string;
  onChange?: (next: number) => void;
}

export function Slider({ min, max, step = 1, unit, value, label, onChange }: SliderProps) {
  return (
    <label className="t-label"
           style={{ display: "inline-flex", alignItems: "center",
                    gap: "var(--sp-2)", color: "var(--mut)" }}>
      <span>{label}</span>
      <input
        type="range"
        min={min} max={max} step={step} value={value}
        onChange={(e) => onChange?.(Number(e.target.value))}
        style={{ accentColor: "var(--ok)" }}
      />
      <span style={{ color: "var(--ink)" }}>
        {value}{unit ? ` ${unit}` : ""}
      </span>
    </label>
  );
}

// ---------------------------------------------------------------- Segmented
export interface SegmentedOption<T extends string = string> {
  value: T;
  label: string;
}

export interface SegmentedProps<T extends string = string> {
  options: readonly SegmentedOption<T>[];
  value: T;
  label: string;
  onChange?: (next: T) => void;
}

export function Segmented<T extends string>({
  options, value, label, onChange,
}: SegmentedProps<T>) {
  return (
    <div role="radiogroup" aria-label={label}
         style={{ display: "inline-flex", border: "1px solid var(--ln)",
                  borderRadius: "var(--r-md)", overflow: "hidden" }}>
      {options.map((o) => {
        const on = o.value === value;
        return (
          <button
            key={o.value}
            type="button"
            role="radio"
            aria-checked={on}
            onClick={() => onChange?.(o.value)}
            className="t-label"
            style={{
              minHeight: "var(--hit-min)", padding: "0 var(--sp-3)", border: "none",
              background: on ? "var(--ok-bg)" : "transparent",
              color: on ? "var(--ok)" : "var(--mut)", cursor: "pointer",
            }}
          >
            {o.label}
          </button>
        );
      })}
    </div>
  );
}

// ---------------------------------------------------------------- Panel
export interface PanelProps {
  title: string;
  actions?: ReactNode;
  children?: ReactNode;
}

export function Panel({ title, actions, children }: PanelProps) {
  return (
    <section
      style={{
        border: "1px solid var(--ln)", borderRadius: "var(--r-lg)",
        background: "var(--srf)", overflow: "hidden",
      }}
    >
      <header
        style={{
          display: "flex", alignItems: "center", justifyContent: "space-between",
          gap: "var(--sp-3)", padding: "var(--sp-2) var(--sp-3)",
          borderBottom: "1px solid var(--ln-soft)",
        }}
      >
        <h2 className="t-label" style={{ margin: 0, color: "var(--ink)" }}>{title}</h2>
        {actions ? <div style={{ display: "flex", gap: "var(--sp-2)" }}>{actions}</div> : null}
      </header>
      <div style={{ padding: "var(--sp-3)" }}>{children}</div>
    </section>
  );
}

// ---------------------------------------------------------------- Modal
export interface ModalProps {
  title: string;
  onClose: () => void;
  children?: ReactNode;
}

export function Modal({ title, onClose, children }: ModalProps) {
  // §7: it leaves the way it came. `onClose` is called once the exit has
  // played, so the caller's unmount does not cut the animation off — and
  // immediately when motion is off, so nobody is made to wait for a frame
  // they asked not to see.
  const { leaving, dismiss } = useDismiss(onClose);
  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={title}
      // `scrim`, not the chrome material: this used to be `--srf-2`, which in
      // the LIGHT theme is a white veil — a light translucent surface with a
      // white card stacked on it, which is the one combination that destroys
      // legibility. A scrim dims and pushes the background back, in both
      // themes, and it blurs rather than only darkening.
      className={leaving ? "scrim scrim-out" : "scrim"}
      style={{
        position: "fixed", inset: 0, display: "grid", placeItems: "center",
        zIndex: 20,
      }}
    >
      <div className={leaving ? "dematerialize" : "materialize"}
           // Opaque, and a bigger surface than the chrome, so it carries a
           // real shadow and a defined edge rather than more translucency.
           style={{ minWidth: "20rem", maxWidth: "40rem", background: "var(--srf)",
                    border: "1px solid var(--ln)", borderRadius: "var(--r-lg)",
                    // §12: the biggest surface on screen, so the deepest
                    // shadow. Depth is how an opaque sheet reads as thick.
                    boxShadow: "var(--shadow-lg)" }}>
        <header style={{ display: "flex", alignItems: "center",
                         justifyContent: "space-between", padding: "var(--sp-2) var(--sp-3)",
                         borderBottom: "1px solid var(--ln-soft)" }}>
          <h2 className="t-h3" style={{ margin: 0, color: "var(--ink)" }}>{title}</h2>
          <IconButton label={`Close ${title}`} icon="✕" onClick={dismiss} />
        </header>
        <div style={{ padding: "var(--sp-4)" }}>{children}</div>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------- Toast
export interface ToastProps {
  kind: "info" | "ok" | "warn" | "error";
  children: ReactNode;
  onDismiss?: () => void;
}

const TOAST_TONE: Record<ToastProps["kind"], Tone> = {
  info: "info", ok: "ok", warn: "warn", error: "hot",
};

export function Toast({ kind, children, onDismiss }: ToastProps) {
  // Dismissing a toast is the same shape of act as closing a dialog, so it
  // takes the same exit. `onDismiss` is optional, so the hook gets a no-op
  // rather than a conditional call — a hook cannot be called conditionally.
  const { leaving, dismiss } = useDismiss(onDismiss ?? (() => {}));
  return (
    <div
      // Not role="alert": a toast interrupting a screen reader mid-sentence is
      // worse than arriving a moment later. Errors that must interrupt use
      // their own inline text.
      role="status"
      style={{ ...badgeStyle(TOAST_TONE[kind]), padding: "var(--sp-2) var(--sp-3)",
               borderRadius: "var(--r-md)" }}
      className={leaving ? "t-body dematerialize" : "t-body materialize"}
    >
      {children}
      {onDismiss ? <IconButton label="Dismiss notice" icon="✕" onClick={dismiss} /> : null}
    </div>
  );
}

// ---------------------------------------------------------------- ModelBadge
export interface ModelBadgeProps {
  model: string;
  locality: "local" | "cloud";
  /** Shown for a cloud model, because "which company" is the real question. */
  provider?: string | null;
}

export const CLOUD_MODEL_NOTE = "sends redacted text";

export function ModelBadge({ model, locality, provider }: ModelBadgeProps) {
  const cloud = locality === "cloud";
  return (
    <span
      className="t-label"
      data-testid="model-badge"
      data-locality={locality}
      style={badgeStyle(cloud ? "warn" : "ok")}
    >
      <span>{cloud ? "CLOUD" : "LOCAL"}</span>
      <span style={{ color: "var(--ink)" }}>{model}</span>
      {cloud && provider ? <span>{provider}</span> : null}
      {cloud ? <span style={{ color: "var(--mut)" }}>{CLOUD_MODEL_NOTE}</span> : null}
    </span>
  );
}

// ---------------------------------------------------------------- OutboundBadge
export type OutboundKind =
  | "deep_inspection" | "route_probes" | "cloud_sources" | "cloud_ai" | "remote";

export interface OutboundBadgeProps {
  kind: OutboundKind;
  /** e.g. the app count for deep inspection. */
  detail?: string | null;
  onOpenSettings?: () => void;
}

const OUTBOUND_TEXT: Record<OutboundKind, string> = {
  deep_inspection: "DEEP INSPECTION ON",
  route_probes: "ROUTE PROBES ON",
  cloud_sources: "CLOUD SOURCES ON",
  cloud_ai: "CLOUD AI ON",
  remote: "REMOTE AGENT CONNECTED",
};

export function OutboundBadge({ kind, detail, onOpenSettings }: OutboundBadgeProps) {
  const text = detail ? `${OUTBOUND_TEXT[kind]} · ${detail}` : OUTBOUND_TEXT[kind];
  const style = { ...badgeStyle("warn"), padding: "0 var(--sp-2)" };
  return onOpenSettings ? (
    <button type="button" className="t-label" data-testid={`outbound-${kind}`}
            style={{ ...style, cursor: "pointer" }} onClick={onOpenSettings}>
      {text}
    </button>
  ) : (
    <span className="t-label" data-testid={`outbound-${kind}`} style={style}>{text}</span>
  );
}

// ---------------------------------------------------------------- CachedLabel
export interface CachedLabelProps {
  /** When the data was captured, not when it was rendered. */
  at: string;
}

export function CachedLabel({ at }: CachedLabelProps) {
  return (
    <span className="t-meta" data-testid="cached-label" style={{ color: "var(--dim)" }}>
      cached · as of {at}
    </span>
  );
}

// ---------------------------------------------------------------- HistoryBadge
export interface HistoryRecord {
  first_seen_today: boolean;
  times_seen?: number;
  last_seen?: string;
}

export interface HistoryBadgeProps {
  record: HistoryRecord;
}

export function HistoryBadge({ record }: HistoryBadgeProps) {
  const text = record.first_seen_today
    ? "first seen today"
    : `seen ${record.times_seen ?? 0} times · last ${record.last_seen ?? "unknown"}`;
  return (
    <span className="t-meta" data-testid="history-badge"
          style={{ color: record.first_seen_today ? "var(--warn)" : "var(--mut)" }}>
      {text}
    </span>
  );
}

// ---------------------------------------------------------------- RedactedValue
export interface RedactedValueProps {
  reason: string;
}

export function RedactedValue({ reason }: RedactedValueProps) {
  return (
    <span className="t-code" data-testid="redacted" title={reason}
          style={{ color: "var(--warn)" }}>
      ●●●●●●●● <span className="t-label">REDACTED BEFORE WRITE</span>
    </span>
  );
}

// ---------------------------------------------------------------- ProgressSteps
export interface ProgressStep {
  id: string;
  title: string;
  state: "pending" | "running" | "done" | "failed";
}

export interface ProgressStepsProps {
  steps: readonly ProgressStep[];
}

const STEP_TONE: Record<ProgressStep["state"], Tone> = {
  pending: "neutral", running: "info", done: "ok", failed: "hot",
};

export function ProgressSteps({ steps }: ProgressStepsProps) {
  return (
    <ol style={{ display: "flex", gap: "var(--sp-3)", listStyle: "none",
                 margin: 0, padding: 0 }}>
      {steps.map((s, i) => (
        <li key={s.id} className="t-label" style={{ color: FG[STEP_TONE[s.state]] }}>
          <span style={{ color: "var(--dim)" }}>
            {String(i + 1).padStart(2, "0")}
          </span>{" "}
          {s.title}
          {s.state === "running" ? (
            <span aria-hidden="true"
                  style={{ animation: "ckPulse 1.1s infinite" }}> ●</span>
          ) : null}
        </li>
      ))}
    </ol>
  );
}

// ---------------------------------------------------------------- AgentHealthStrip
export interface AgentHealthStripProps {
  state: "healthy" | "attention" | "integrity";
  reason?: string | null;
}

export function AgentHealthStrip({ state, reason }: AgentHealthStripProps) {
  const tone: Tone =
    state === "integrity" ? "hot" : state === "attention" ? "warn" : "ok";
  const text =
    state === "integrity"
      ? `Agent integrity at risk — ${reason ?? "unknown reason"}`
      : state === "attention"
        ? `Needs attention — ${reason ?? "see modules"}`
        : "Symbiot is healthy";
  return (
    <div
      // "integrity" is not dismissible, by design: see agent-health-strip. The
      // strip therefore carries no dismiss control at all rather than hiding
      // one conditionally, so there is nothing to re-enable by mistake.
      role={state === "integrity" ? "alert" : "status"}
      data-testid="health-strip"
      data-state={state}
      className="t-label"
      style={{
        display: "flex", alignItems: "center", gap: "var(--sp-2)",
        padding: "var(--sp-1) var(--sp-3)", background: BG[tone], color: FG[tone],
        borderBottom: "1px solid var(--ln)",
      }}
    >
      {text}
    </div>
  );
}
